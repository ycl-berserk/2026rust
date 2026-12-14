use crate::error::NetResult;
use crate::protocol::{
    read_frame, write_message, WireMessage, MAX_FRAME_BYTES, MAX_MESSAGE_BYTES, PROTOCOL_VERSION,
};
use crate::transport::{
    bind_tcp_listener, connect_tcp, handshake_with_version, spawn_udp_discovery, StreamTransport,
};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tcanvas_core::{RoomDocument, RoomState, SyncOp};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{mpsc, watch, RwLock};
use tokio::time::{interval, Duration};

// Peers predating terminal sessions have no session IDs. Keep sending their
// original raw streams, but don't send variants their decoder cannot parse.
fn legacy_message(msg: WireMessage) -> Option<WireMessage> {
    match msg {
        WireMessage::ShellSession { .. } | WireMessage::ChatHistory { .. } => None,
        WireMessage::SyncOp {
            from_node_id,
            op: SyncOp::EditWidget { widget, .. },
        } => Some(WireMessage::SyncOp {
            from_node_id,
            op: SyncOp::UpsertWidget { widget },
        }),
        WireMessage::RemoteShellRawV2 {
            widget_id, bytes, ..
        } => Some(WireMessage::RemoteShellRaw { widget_id, bytes }),
        WireMessage::RemoteShellInputV2 {
            widget_id, bytes, ..
        } => Some(WireMessage::RemoteShellInput { widget_id, bytes }),
        other => Some(other),
    }
}

/// Event delivered from the network layer to the CLI/TUI application loop.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum NetEvent {
    /// A new peer authenticated and connected.
    PeerConnected {
        /// Peer node ID.
        node_id: String,
        /// Peer display name.
        user_name: String,
    },
    /// A peer disconnected.
    PeerDisconnected {
        /// Peer node ID.
        node_id: String,
    },
    /// A wire message was received from `from_node_id`.
    Message {
        /// Sender node ID.
        from_node_id: String,
        /// Decoded message.
        msg: WireMessage,
    },
}

/// Manages active peer connections, deduplication by `node_id`, heartbeats,
/// and broadcast synchronization.
#[derive(Clone)]
pub struct PeerManager {
    local_node_id: String,
    local_user_name: watch::Sender<String>,
    heartbeat_seq: Arc<AtomicU64>,
    token_hash: [u8; 32],
    peers: Arc<RwLock<HashMap<String, mpsc::UnboundedSender<WireMessage>>>>,
    connecting: Arc<RwLock<HashSet<String>>>,
    events_tx: mpsc::UnboundedSender<NetEvent>,
}

impl PeerManager {
    /// Create a new [`PeerManager`] and return `(manager, events_rx)`.
    #[must_use]
    pub fn new(
        local_node_id: impl Into<String>,
        local_user_name: impl Into<String>,
        token_hash: [u8; 32],
    ) -> (Self, mpsc::UnboundedReceiver<NetEvent>) {
        let (events_tx, events_rx) = mpsc::unbounded_channel();
        let manager = Self {
            local_node_id: local_node_id.into(),
            local_user_name: watch::Sender::new(local_user_name.into()),
            heartbeat_seq: Arc::new(AtomicU64::new(0)),
            token_hash,
            peers: Arc::new(RwLock::new(HashMap::new())),
            connecting: Arc::new(RwLock::new(HashSet::new())),
            events_tx,
        };
        (manager, events_rx)
    }

    /// Return the current local display name across all network tasks.
    #[must_use]
    pub fn user_name(&self) -> String {
        self.local_user_name.borrow().clone()
    }

    /// Advertise the new name to connected peers and future joins.
    pub async fn set_user_name(&self, user_name: String) {
        self.local_user_name.send_replace(user_name);
        self.send_heartbeat().await;
    }

    async fn send_heartbeat(&self) {
        self.broadcast(WireMessage::Heartbeat {
            node_id: self.local_node_id.clone(),
            seq: self.heartbeat_seq.fetch_add(1, Ordering::Relaxed) + 1,
            user_name: Some(self.user_name()),
        })
        .await;
    }

    /// Return the number of currently connected peers.
    pub async fn peer_count(&self) -> usize {
        self.peers.read().await.len()
    }

    /// Broadcast a [`WireMessage`] to all connected peers.
    pub async fn broadcast(&self, msg: WireMessage) {
        let senders: Vec<mpsc::UnboundedSender<WireMessage>> =
            { self.peers.read().await.values().cloned().collect() };
        for tx in senders {
            let _ = tx.send(msg.clone());
        }
    }

    /// Send a [`WireMessage`] to a specific peer `node_id`.
    pub async fn send_to(&self, node_id: &str, msg: WireMessage) {
        let _ = self.try_send_to(node_id, msg).await;
    }

    /// Return true if the peer still has an open outbound queue and the message
    /// was queued. This does not imply the remote application has processed it.
    pub async fn try_send_to(&self, node_id: &str, msg: WireMessage) -> bool {
        self.peers
            .read()
            .await
            .get(node_id)
            .is_some_and(|tx| tx.send(msg).is_ok())
    }

    /// Attach any authenticated bidirectional stream (TCP or `tokio::io::duplex`),
    /// perform the token handshake, exchange `FullStateSnapshot`, and spawn read/write loops.
    pub async fn attach_stream<S>(
        &self,
        stream: S,
        initial_state: Arc<RwLock<RoomState>>,
    ) -> NetResult<String>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let mut transport = StreamTransport::new(stream);
        let (remote_id, remote_name, protocol) = handshake_with_version(
            &mut transport,
            &self.local_node_id,
            &self.user_name(),
            self.token_hash,
        )
        .await?;

        let (out_tx, mut out_rx) = mpsc::unbounded_channel::<WireMessage>();
        {
            // Register the sender only after queuing the initial snapshot. Keep
            // the room read lock up to registration so no edit can fall between.
            let state = initial_state.read().await;
            let mut guard = self.peers.write().await;
            if guard.contains_key(&remote_id) {
                return Ok(remote_id);
            }
            let _ = out_tx.send(WireMessage::FullStateSnapshot {
                from_node_id: self.local_node_id.clone(),
                state: RoomDocument::from_state(&state),
            });
            guard.insert(remote_id.clone(), out_tx);
        }

        let _ = self.events_tx.send(NetEvent::PeerConnected {
            node_id: remote_id.clone(),
            user_name: remote_name,
        });

        let (mut reader, mut writer) = transport.into_halves();
        let peers_ref = Arc::clone(&self.peers);
        let events_tx = self.events_tx.clone();
        let peer_id_for_read = remote_id.clone();

        tokio::spawn(async move {
            let send = async {
                let legacy = protocol < PROTOCOL_VERSION;
                let limit = if legacy {
                    MAX_FRAME_BYTES
                } else {
                    MAX_MESSAGE_BYTES
                };
                while let Some(mut msg) = out_rx.recv().await {
                    if legacy {
                        let Some(converted) = legacy_message(msg) else {
                            continue;
                        };
                        msg = converted;
                    }
                    write_message(&mut writer, &msg, limit).await?;
                }
                NetResult::Ok(())
            };
            let receive = async {
                while let Some(msg) = read_frame(&mut reader).await? {
                    if events_tx
                        .send(NetEvent::Message {
                            from_node_id: peer_id_for_read.clone(),
                            msg,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
                NetResult::Ok(())
            };
            // Failure in either direction must close both halves. A stale
            // sender left in the peer map would prevent automatic reconnection.
            let result = tokio::select! {
                result = send => result,
                result = receive => result,
            };
            if let Err(error) = result {
                eprintln!("Peer {peer_id_for_read} sync failed: {error}");
            }
            peers_ref.write().await.remove(&peer_id_for_read);
            let _ = events_tx.send(NetEvent::PeerDisconnected {
                node_id: peer_id_for_read,
            });
        });

        Ok(remote_id)
    }

    /// Start TCP listener, UDP discovery (best-effort), and heartbeat loop for LAN mode.
    pub async fn start_lan_services(
        &self,
        udp_port: u16,
        state: Arc<RwLock<RoomState>>,
    ) -> NetResult<u16> {
        let (listener, tcp_port) = bind_tcp_listener().await?;

        // TCP accept loop
        let mgr_accept = self.clone();
        let state_accept = Arc::clone(&state);
        tokio::spawn(async move {
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    break;
                };
                let _ = stream.set_nodelay(true);
                let mgr = mgr_accept.clone();
                let st = Arc::clone(&state_accept);
                tokio::spawn(async move {
                    let _ = mgr.attach_stream(stream, st).await;
                });
            }
        });

        // UDP discovery loop (non-fatal if UDP port is already bound on same host)
        if let Ok(mut rx) = spawn_udp_discovery(
            udp_port,
            tcp_port,
            self.local_node_id.clone(),
            self.local_user_name.subscribe(),
            self.token_hash,
        )
        .await
        {
            let mgr_disc = self.clone();
            let state_disc = Arc::clone(&state);
            tokio::spawn(async move {
                while let Some((addr, beacon)) = rx.recv().await {
                    let should_dial = mgr_disc.try_begin_connect(&beacon.node_id).await;
                    if should_dial {
                        let mgr = mgr_disc.clone();
                        let st = Arc::clone(&state_disc);
                        let target_id = beacon.node_id;
                        tokio::spawn(async move {
                            mgr.dial_peer(addr, &target_id, st).await;
                        });
                    }
                }
            });
        }

        // Periodic heartbeat loop
        let mgr_hb = self.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(5));
            loop {
                ticker.tick().await;
                mgr_hb.send_heartbeat().await;
            }
        });

        Ok(tcp_port)
    }

    async fn try_begin_connect(&self, remote_id: &str) -> bool {
        if remote_id == self.local_node_id {
            return false;
        }
        // Deterministic tie-breaker: only the lexicographically smaller node_id dials outbound
        // to avoid duplicate simultaneous connections, unless not connected yet.
        if self.peers.read().await.contains_key(remote_id) {
            return false;
        }
        let mut conn = self.connecting.write().await;
        if conn.contains(remote_id) {
            return false;
        }
        conn.insert(remote_id.to_string());
        true
    }

    async fn dial_peer(&self, addr: SocketAddr, target_id: &str, state: Arc<RwLock<RoomState>>) {
        if let Ok(stream) = tokio::net::TcpStream::connect(addr).await {
            let _ = stream.set_nodelay(true);
            let _ = self.attach_stream(stream, state).await;
        }
        self.connecting.write().await.remove(target_id);
    }

    /// Connect directly to a known TCP socket address (useful for localhost testing or manual join).
    pub async fn connect_addr(
        &self,
        addr: SocketAddr,
        state: Arc<RwLock<RoomState>>,
    ) -> NetResult<String> {
        let transport = connect_tcp(addr).await?;
        let (r, w) = transport.into_halves();
        let combined = r.unsplit(w);
        self.attach_stream(combined, state).await
    }
}
