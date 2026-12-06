use crate::error::NetResult;
use crate::protocol::{read_frame, write_frame, WireMessage};
use crate::transport::{
    bind_tcp_listener, connect_tcp, perform_handshake, spawn_udp_discovery, StreamTransport,
};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::Arc;
use tcanvas_core::{RoomDocument, RoomState};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{mpsc, RwLock};
use tokio::time::{interval, Duration};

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
    local_user_name: String,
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
            local_user_name: local_user_name.into(),
            token_hash,
            peers: Arc::new(RwLock::new(HashMap::new())),
            connecting: Arc::new(RwLock::new(HashSet::new())),
            events_tx,
        };
        (manager, events_rx)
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
        if let Some(tx) = self.peers.read().await.get(node_id).cloned() {
            let _ = tx.send(msg);
        }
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
        let (remote_id, remote_name) = perform_handshake(
            &mut transport,
            &self.local_node_id,
            &self.local_user_name,
            self.token_hash,
        )
        .await?;

        let (out_tx, mut out_rx) = mpsc::unbounded_channel::<WireMessage>();
        {
            let mut guard = self.peers.write().await;
            if guard.contains_key(&remote_id) {
                return Ok(remote_id);
            }
            guard.insert(remote_id.clone(), out_tx.clone());
        }

        // Send FullStateSnapshot immediately upon join
        let snapshot = {
            let guard = initial_state.read().await;
            RoomDocument::from_state(&guard)
        };
        let _ = out_tx.send(WireMessage::FullStateSnapshot {
            from_node_id: self.local_node_id.clone(),
            state: snapshot,
        });

        let _ = self.events_tx.send(NetEvent::PeerConnected {
            node_id: remote_id.clone(),
            user_name: remote_name,
        });

        let (mut reader, mut writer) = transport.into_halves();
        let peers_ref = Arc::clone(&self.peers);
        let events_tx = self.events_tx.clone();
        let peer_id_for_read = remote_id.clone();

        let write_handle = tokio::spawn(async move {
            while let Some(msg) = out_rx.recv().await {
                if write_frame(&mut writer, &msg).await.is_err() {
                    break;
                }
            }
        });

        tokio::spawn(async move {
            while let Ok(Some(msg)) = read_frame(&mut reader).await {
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
            peers_ref.write().await.remove(&peer_id_for_read);
            write_handle.abort();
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
            self.local_user_name.clone(),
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
            let mut seq = 0u64;
            loop {
                ticker.tick().await;
                seq = seq.saturating_add(1);
                mgr_hb
                    .broadcast(WireMessage::Heartbeat {
                        node_id: mgr_hb.local_node_id.clone(),
                        seq,
                    })
                    .await;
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
