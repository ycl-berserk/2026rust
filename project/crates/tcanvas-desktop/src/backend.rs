use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tcanvas_core::{
    default_room_file, format_markdown_tables, load_state, save_atomic, LamportClock, RoomState,
    SyncOp, Widget, WidgetComment, WidgetKind,
};
use tcanvas_net::{hash_token, NetEvent, PeerManager, WireMessage};
use tcanvas_pty::PtyTerminal;
use thiserror::Error;
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

/// Errors returned by [`WorkspaceBackend`].
#[derive(Debug, Error)]
pub enum BackendError {
    /// Core domain or persistence error.
    #[error("core error: {0}")]
    Core(#[from] tcanvas_core::CoreError),
    /// Network layer error.
    #[error("network error: {0}")]
    Net(#[from] tcanvas_net::NetError),
    /// PTY spawn or I/O error.
    #[error("pty error: {0}")]
    Pty(#[from] tcanvas_pty::PtyError),
    /// Filesystem I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// Target resource was not found.
    #[error("not found: {0}")]
    NotFound(String),
    /// Lock poisoned or internal synchronization error.
    #[error("internal lock error")]
    Lock,
}

/// Real-time peer metadata exposed to the frontend HUD.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectedPeer {
    /// Peer node ID.
    pub node_id: String,
    /// Peer display name.
    pub user_name: String,
}

/// Ephemeral cursor, camera viewport, and scroll position of a collaborator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerPresencePayload {
    /// Collaborator node ID.
    pub node_id: String,
    /// Collaborator display name.
    pub user_name: String,
    /// Assigned hex color.
    pub color: String,
    /// World X coordinate.
    pub world_x: i64,
    /// World Y coordinate.
    pub world_y: i64,
    /// Camera viewport center world X (for `Follow` mode).
    #[serde(default)]
    pub view_cx: i64,
    /// Camera viewport center world Y (for `Follow` mode).
    #[serde(default)]
    pub view_cy: i64,
    /// Camera zoom in permille (`1000` = 100%).
    #[serde(default)]
    pub view_zoom_permille: u16,
    /// Active widget ID, if any.
    pub active_widget_id: Option<String>,
    /// Normalized scroll ratio in `0..=10000`.
    pub scroll_permille: u16,
    /// Top visible line (1-based).
    pub top_line: u32,
    /// Short scrollbar badge label (e.g. `Bob · L14`).
    pub label: String,
}

/// Room-wide P2P chat message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomChatMessage {
    /// Message UUID.
    pub id: String,
    /// Sender node ID.
    pub sender_id: String,
    /// Sender display name.
    pub sender_name: String,
    /// Sender hex color.
    pub sender_color: String,
    /// Message text.
    pub body: String,
    /// Epoch milliseconds.
    pub sent_at_ms: u64,
}

/// Backend status snapshot returned by `GET /api/status` & `GET /api/state`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendStatus {
    /// Local node UUID.
    pub node_id: String,
    /// Local user display name.
    pub user_name: String,
    /// Shared room token.
    pub room_token: String,
    /// Host operating system / platform label (`windows`, `macos`, `wsl`, `linux`).
    pub os_kind: String,
    /// Detected local LAN IPv4 address (best-effort) for easy peer invite.
    pub lan_ip: String,
    /// Local P2P TCP listening port.
    pub tcp_port: u16,
    /// Workspace root directory used for local file read/write and PTY cwd.
    pub workspace_dir: String,
    /// Connected LAN peers.
    pub peers: Vec<ConnectedPeer>,
}

/// Full hydrated workspace snapshot returned by `GET /api/state`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullStateResponse {
    /// Local node & LAN peer status.
    pub status: BackendStatus,
    /// All active CRDT widgets sorted by `z_index`.
    pub widgets: Vec<Widget>,
    /// Latest ephemeral collaborator presences.
    pub presences: Vec<PeerPresencePayload>,
    /// Recent room chat messages.
    pub chat_messages: Vec<RoomChatMessage>,
    /// Widget IDs currently locked into room-wide Sync Scroll mode.
    pub synced_widget_ids: Vec<String>,
}

/// Workspace file/directory entry for the Mount File Picker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    /// Relative path from workspace root (using forward slashes).
    pub path: String,
    /// Display basename.
    pub name: String,
    /// Whether this entry is a directory.
    pub is_dir: bool,
    /// File size in bytes (`0` for directories).
    pub size: u64,
}

/// Server-Sent Event pushed to connected web/Tauri frontends.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BackendEvent {
    /// A LAN peer connected.
    PeerConnected {
        /// Peer node ID.
        node_id: String,
        /// Peer display name.
        user_name: String,
    },
    /// A LAN peer disconnected.
    PeerDisconnected {
        /// Peer node ID.
        node_id: String,
    },
    /// Full widget snapshot replaced/merged (e.g. after peer join).
    StateSnapshot {
        /// All active CRDT widgets sorted by `z_index`.
        widgets: Vec<Widget>,
    },
    /// A widget was created or updated.
    WidgetUpsert {
        /// Updated widget state.
        widget: Widget,
    },
    /// A widget was moved or resized.
    WidgetMoveResize {
        /// Target widget ID.
        id: String,
        /// World X.
        x: i64,
        /// World Y.
        y: i64,
        /// Width.
        width: u16,
        /// Height.
        height: u16,
        /// Stacking order.
        z_index: u32,
    },
    /// A widget was deleted via tombstone.
    WidgetDelete {
        /// Deleted widget ID.
        id: String,
    },
    /// Live screen update for a running PTY terminal (TUI/fallback mirror).
    PtyOutput {
        /// Shell widget UUID.
        widget_id: String,
        /// Current visible lines from `vt100::Screen`.
        lines: Vec<String>,
    },
    /// Raw ANSI/VT100 byte chunk (Base64 encoded) for native `xterm.js` rendering.
    PtyRaw {
        /// Shell widget UUID.
        widget_id: String,
        /// Base64-encoded raw PTY bytes.
        data_b64: String,
    },
    /// A non-destructive comment was added to a widget.
    CommentAdded {
        /// Target widget UUID.
        widget_id: String,
        /// Added comment.
        comment: WidgetComment,
    },
    /// A widget comment's resolved state changed.
    CommentResolved {
        /// Target widget UUID.
        widget_id: String,
        /// Target comment UUID.
        comment_id: String,
        /// New resolved status.
        resolved: bool,
    },
    /// Ephemeral collaborator cursor & scroll presence.
    ViewportPresence {
        /// Presence payload.
        presence: PeerPresencePayload,
    },
    /// Room-wide synchronized scroll mode toggled for a widget.
    WidgetSyncMode {
        /// Target widget ID.
        widget_id: String,
        /// Whether sync scroll is enabled.
        enabled: bool,
        /// User who toggled it.
        by_name: String,
    },
    /// A room-wide P2P chat message arrived.
    ChatMessage {
        /// Chat message payload.
        message: RoomChatMessage,
    },
    /// Guest requested a shared shell on this host.
    ShellPermissionRequest {
        /// Requesting peer ID.
        requester_id: String,
        /// Requesting peer display name.
        requester_name: String,
        /// Proposed widget UUID.
        widget_id: String,
    },
    /// Host responded to a shared shell request.
    ShellPermissionDecision {
        /// Target widget UUID.
        widget_id: String,
        /// Whether allowed.
        allowed: bool,
        /// Host display name.
        host_name: String,
    },
}

/// Shared Rust service powering both the local HTTP/SSE bridge and Tauri v2 IPC commands.
pub struct WorkspaceBackend {
    node_id: String,
    user_name: String,
    room_token: String,
    tcp_port: u16,
    workspace_dir: PathBuf,
    room_file: PathBuf,
    state: Arc<RwLock<RoomState>>,
    clock: Arc<Mutex<LamportClock>>,
    peers: PeerManager,
    peer_names: Arc<RwLock<HashMap<String, String>>>,
    presences: Arc<RwLock<HashMap<String, PeerPresencePayload>>>,
    synced_widgets: Arc<RwLock<HashSet<Uuid>>>,
    chat_history: Arc<RwLock<Vec<RoomChatMessage>>>,
    ptys: Arc<Mutex<HashMap<Uuid, Arc<Mutex<PtyTerminal>>>>>,
    remote_pty_raw: Arc<Mutex<HashMap<Uuid, Vec<u8>>>>,
    events_tx: broadcast::Sender<BackendEvent>,
    dirty: Arc<AtomicBool>,
}

impl WorkspaceBackend {
    /// Initialize room state, start LAN UDP discovery & TCP sync, and spawn background tasks.
    pub async fn start(
        room_token: String,
        user_name: String,
        udp_port: u16,
        workspace_dir: PathBuf,
        room_file: Option<PathBuf>,
        connect_addr: Option<SocketAddr>,
    ) -> Result<Arc<Self>, BackendError> {
        let node_id = Uuid::new_v4().to_string();
        let save_path =
            room_file.unwrap_or_else(|| workspace_dir.join(default_room_file(&room_token)));
        let loaded = if save_path.exists() {
            load_state(&save_path)?
        } else {
            RoomState::new(&room_token)
        };
        let state = Arc::new(RwLock::new(loaded));
        let clock = Arc::new(Mutex::new(LamportClock::new(&node_id)));

        let token_hash = hash_token(&room_token);
        let (peers, mut net_rx) = PeerManager::new(&node_id, &user_name, token_hash);
        let tcp_port = peers
            .start_lan_services(udp_port, Arc::clone(&state))
            .await?;

        if let Some(addr) = connect_addr {
            let mgr = peers.clone();
            let st = Arc::clone(&state);
            tokio::spawn(async move {
                let _ = mgr.connect_addr(addr, st).await;
            });
        }

        let (events_tx, _) = broadcast::channel::<BackendEvent>(512);
        let peer_names = Arc::new(RwLock::new(HashMap::new()));
        let presences = Arc::new(RwLock::new(HashMap::new()));
        let synced_widgets = Arc::new(RwLock::new(HashSet::new()));
        let chat_history = Arc::new(RwLock::new(Vec::new()));
        let dirty = Arc::new(AtomicBool::new(false));

        let backend = Arc::new(Self {
            node_id,
            user_name,
            room_token,
            tcp_port,
            workspace_dir,
            room_file: save_path,
            state,
            clock,
            peers,
            peer_names,
            presences,
            synced_widgets,
            chat_history,
            ptys: Arc::new(Mutex::new(HashMap::new())),
            remote_pty_raw: Arc::new(Mutex::new(HashMap::new())),
            events_tx,
            dirty,
        });

        // 0. Auto-reattach persisted local shells owned by this user so no zombie terminals remain
        let owned_shell_ids: Vec<Uuid> = {
            let guard = backend.state.read().await;
            guard
                .widgets
                .values()
                .filter_map(|w| match &w.kind {
                    WidgetKind::Shell { owner_name, .. } if owner_name == &backend.user_name => {
                        Some(w.id)
                    }
                    _ => None,
                })
                .collect()
        };
        for wid in owned_shell_ids {
            let _ = backend.spawn_pty_for_existing_widget(wid, 24, 84).await;
        }

        // 1. Pump `tcanvas-net` NetEvents into CRDT state and SSE stream
        let bg = Arc::clone(&backend);
        tokio::spawn(async move {
            while let Some(ev) = net_rx.recv().await {
                bg.handle_net_event(ev).await;
            }
        });

        // 2. Non-blocking debounced `.tcanvas` background persistence (1s interval via spawn_blocking)
        let persist_bg = Arc::clone(&backend);
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(tokio::time::Duration::from_millis(1000));
            loop {
                ticker.tick().await;
                if persist_bg.dirty.swap(false, Ordering::AcqRel) {
                    let _ = persist_bg.save_room_now().await;
                }
            }
        });

        Ok(backend)
    }

    async fn handle_net_event(self: &Arc<Self>, event: NetEvent) {
        match event {
            NetEvent::PeerConnected { node_id, user_name } => {
                self.peer_names
                    .write()
                    .await
                    .insert(node_id.clone(), user_name.clone());
                let _ = self.events_tx.send(BackendEvent::PeerConnected {
                    node_id: node_id.clone(),
                    user_name,
                });

                // Hydrate the newly joined peer with full ANSI color history of all local live PTYs
                let histories: Vec<(Uuid, Vec<u8>)> = {
                    if let Ok(guard) = self.ptys.lock() {
                        guard
                            .iter()
                            .filter_map(|(wid, pty_arc)| {
                                let bytes = pty_arc.lock().ok()?.raw_history_bytes();
                                if bytes.is_empty() {
                                    None
                                } else {
                                    Some((*wid, bytes))
                                }
                            })
                            .collect()
                    } else {
                        Vec::new()
                    }
                };
                for (widget_id, bytes) in histories {
                    self.peers
                        .send_to(&node_id, WireMessage::RemoteShellRaw { widget_id, bytes })
                        .await;
                }
            }
            NetEvent::PeerDisconnected { node_id } => {
                self.peer_names.write().await.remove(&node_id);
                self.presences.write().await.remove(&node_id);
                let _ = self
                    .events_tx
                    .send(BackendEvent::PeerDisconnected { node_id });
            }
            NetEvent::Message { msg, .. } => match msg {
                WireMessage::FullStateSnapshot { state: doc, .. } => {
                    let incoming = doc.into_state();
                    let widgets = {
                        let mut guard = self.state.write().await;
                        guard.merge_state(&incoming);
                        guard.sorted_widgets().into_iter().cloned().collect()
                    };
                    self.mark_dirty();
                    let _ = self.events_tx.send(BackendEvent::StateSnapshot { widgets });
                }
                WireMessage::SyncOp { op, .. } => {
                    if let Ok(mut clk) = self.clock.lock() {
                        clk.witness(op.max_lamport_ts());
                    }
                    let is_ephemeral = matches!(
                        op,
                        SyncOp::CursorMove { .. } | SyncOp::ShellOutputUpdate { .. }
                    );
                    let changed = self.state.write().await.apply_op(&op);
                    if changed && !is_ephemeral {
                        self.mark_dirty();
                    }
                    match op {
                        SyncOp::UpsertWidget { widget } => {
                            let _ = self.events_tx.send(BackendEvent::WidgetUpsert { widget });
                        }
                        SyncOp::MoveResizeWidget {
                            id,
                            x,
                            y,
                            width,
                            height,
                            z_index,
                            ..
                        } => {
                            let _ = self.events_tx.send(BackendEvent::WidgetMoveResize {
                                id: id.to_string(),
                                x,
                                y,
                                width,
                                height,
                                z_index,
                            });
                        }
                        SyncOp::DeleteWidget { id, .. } => {
                            let _ = self
                                .events_tx
                                .send(BackendEvent::WidgetDelete { id: id.to_string() });
                        }
                        SyncOp::ShellOutputUpdate {
                            widget_id,
                            screen_lines,
                            ..
                        } => {
                            let _ = self.events_tx.send(BackendEvent::PtyOutput {
                                widget_id: widget_id.to_string(),
                                lines: screen_lines,
                            });
                        }
                        SyncOp::AddComment {
                            widget_id, comment, ..
                        } => {
                            let _ = self.events_tx.send(BackendEvent::CommentAdded {
                                widget_id: widget_id.to_string(),
                                comment,
                            });
                        }
                        SyncOp::ResolveComment {
                            widget_id,
                            comment_id,
                            resolved,
                            ..
                        } => {
                            let _ = self.events_tx.send(BackendEvent::CommentResolved {
                                widget_id: widget_id.to_string(),
                                comment_id: comment_id.to_string(),
                                resolved,
                            });
                        }
                        SyncOp::CursorMove { .. } | SyncOp::SetPixelsBatch { .. } => {}
                    }
                }
                WireMessage::ViewportPresence {
                    node_id,
                    user_name,
                    color,
                    world_x,
                    world_y,
                    view_cx,
                    view_cy,
                    view_zoom_permille,
                    active_widget_id,
                    scroll_permille,
                    top_line,
                    label,
                } => {
                    let presence = PeerPresencePayload {
                        node_id: node_id.clone(),
                        user_name,
                        color,
                        world_x,
                        world_y,
                        view_cx,
                        view_cy,
                        view_zoom_permille,
                        active_widget_id: active_widget_id.map(|id| id.to_string()),
                        scroll_permille,
                        top_line,
                        label,
                    };
                    self.presences
                        .write()
                        .await
                        .insert(node_id, presence.clone());
                    let _ = self
                        .events_tx
                        .send(BackendEvent::ViewportPresence { presence });
                }
                WireMessage::WidgetSyncMode {
                    widget_id,
                    enabled,
                    by_name,
                } => {
                    {
                        let mut guard = self.synced_widgets.write().await;
                        if enabled {
                            guard.insert(widget_id);
                        } else {
                            guard.remove(&widget_id);
                        }
                    }
                    let _ = self.events_tx.send(BackendEvent::WidgetSyncMode {
                        widget_id: widget_id.to_string(),
                        enabled,
                        by_name,
                    });
                }
                WireMessage::ShellPermissionRequest {
                    requester_id,
                    requester_name,
                    widget_id,
                } => {
                    let _ = self.events_tx.send(BackendEvent::ShellPermissionRequest {
                        requester_id,
                        requester_name,
                        widget_id: widget_id.to_string(),
                    });
                }
                WireMessage::ShellPermissionDecision {
                    widget_id,
                    allowed,
                    host_name,
                    ..
                } => {
                    let _ = self.events_tx.send(BackendEvent::ShellPermissionDecision {
                        widget_id: widget_id.to_string(),
                        allowed,
                        host_name,
                    });
                }
                WireMessage::RemoteShellInput { widget_id, bytes } => {
                    let wrote = self
                        .write_local_pty_only(widget_id, &bytes)
                        .unwrap_or(false);
                    if !wrote {
                        let is_owned_by_me = {
                            let guard = self.state.read().await;
                            matches!(
                                guard.widgets.get(&widget_id).map(|w| &w.kind),
                                Some(WidgetKind::Shell { owner_name, .. })
                                    if owner_name == &self.user_name
                            )
                        };
                        if is_owned_by_me
                            && self
                                .spawn_pty_for_existing_widget(widget_id, 24, 84)
                                .await
                                .is_ok()
                        {
                            let _ = self.write_local_pty_only(widget_id, &bytes);
                        }
                    }
                }
                WireMessage::RemoteShellRaw { widget_id, bytes } => {
                    if !bytes.is_empty() {
                        if let Ok(mut guard) = self.remote_pty_raw.lock() {
                            const MAX_REMOTE_RAW: usize = 256 * 1024;
                            let buf = guard.entry(widget_id).or_default();
                            buf.extend_from_slice(&bytes);
                            if buf.len() > MAX_REMOTE_RAW {
                                let excess = buf.len() - MAX_REMOTE_RAW;
                                buf.drain(0..excess);
                            }
                        }
                        let _ = self.events_tx.send(BackendEvent::PtyRaw {
                            widget_id: widget_id.to_string(),
                            data_b64: encode_base64(&bytes),
                        });
                    }
                }
                WireMessage::ChatMessage {
                    id,
                    sender_id,
                    sender_name,
                    sender_color,
                    body,
                    sent_at_ms,
                } => {
                    let msg = RoomChatMessage {
                        id: id.to_string(),
                        sender_id,
                        sender_name,
                        sender_color,
                        body,
                        sent_at_ms,
                    };
                    self.push_chat_message(msg.clone()).await;
                    let _ = self
                        .events_tx
                        .send(BackendEvent::ChatMessage { message: msg });
                }
                WireMessage::Handshake { .. } | WireMessage::Heartbeat { .. } => {}
            },
        }
    }

    /// Subscribe to real-time backend events (for SSE or Tauri event emitter).
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<BackendEvent> {
        self.events_tx.subscribe()
    }

    /// Return current status and connected LAN peers.
    pub async fn status(&self) -> BackendStatus {
        let map = self.peer_names.read().await;
        let peers = map
            .iter()
            .map(|(node_id, user_name)| ConnectedPeer {
                node_id: node_id.clone(),
                user_name: user_name.clone(),
            })
            .collect();
        BackendStatus {
            node_id: self.node_id.clone(),
            user_name: self.user_name.clone(),
            room_token: self.room_token.clone(),
            os_kind: detect_os_kind(),
            lan_ip: detect_lan_ip(),
            tcp_port: self.tcp_port,
            workspace_dir: self.workspace_dir.display().to_string(),
            peers,
        }
    }

    /// Return full hydrated workspace state (status + CRDT widgets + peer presences + room chat).
    pub async fn full_state(&self) -> FullStateResponse {
        let status = self.status().await;
        let widgets = {
            let guard = self.state.read().await;
            guard.sorted_widgets().into_iter().cloned().collect()
        };
        let presences = self.presences.read().await.values().cloned().collect();
        let chat_messages = self.chat_history.read().await.clone();
        let synced_widget_ids = self
            .synced_widgets
            .read()
            .await
            .iter()
            .map(ToString::to_string)
            .collect();
        FullStateResponse {
            status,
            widgets,
            presences,
            chat_messages,
            synced_widget_ids,
        }
    }

    /// Toggle room-wide synchronized scrolling for a widget and broadcast to all peers.
    pub async fn set_widget_sync_mode(&self, widget_id: Uuid, enabled: bool) {
        {
            let mut guard = self.synced_widgets.write().await;
            if enabled {
                guard.insert(widget_id);
            } else {
                guard.remove(&widget_id);
            }
        }
        let _ = self.events_tx.send(BackendEvent::WidgetSyncMode {
            widget_id: widget_id.to_string(),
            enabled,
            by_name: self.user_name.clone(),
        });
        self.peers
            .broadcast(WireMessage::WidgetSyncMode {
                widget_id,
                enabled,
                by_name: self.user_name.clone(),
            })
            .await;
    }

    /// Broadcast a room-wide P2P chat message to all LAN peers.
    pub async fn send_chat(&self, sender_color: String, body: String) -> RoomChatMessage {
        let id = Uuid::new_v4();
        let sent_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let msg = RoomChatMessage {
            id: id.to_string(),
            sender_id: self.node_id.clone(),
            sender_name: self.user_name.clone(),
            sender_color: sender_color.clone(),
            body: body.clone(),
            sent_at_ms,
        };
        self.push_chat_message(msg.clone()).await;
        let _ = self.events_tx.send(BackendEvent::ChatMessage {
            message: msg.clone(),
        });
        self.peers
            .broadcast(WireMessage::ChatMessage {
                id,
                sender_id: self.node_id.clone(),
                sender_name: self.user_name.clone(),
                sender_color,
                body,
                sent_at_ms,
            })
            .await;
        msg
    }

    async fn push_chat_message(&self, msg: RoomChatMessage) {
        let mut hist = self.chat_history.write().await;
        if hist.iter().any(|m| m.id == msg.id) {
            return;
        }
        hist.push(msg);
        if hist.len() > 200 {
            let drain = hist.len() - 200;
            hist.drain(0..drain);
        }
    }

    /// Connect directly to a peer TCP address (`IP:PORT`).
    pub async fn connect_peer(&self, addr: SocketAddr) -> Result<String, BackendError> {
        let peer_id = self
            .peers
            .connect_addr(addr, Arc::clone(&self.state))
            .await?;
        Ok(peer_id)
    }

    /// Create or update a floating widget in CRDT state and broadcast to LAN peers.
    #[allow(clippy::too_many_arguments)]
    pub async fn upsert_widget(
        &self,
        id: Option<Uuid>,
        x: i64,
        y: i64,
        width: u16,
        height: u16,
        z_index: Option<u32>,
        kind: WidgetKind,
    ) -> Result<Widget, BackendError> {
        let widget_id = id.unwrap_or_else(Uuid::new_v4);
        let ts = self.next_ts()?;
        let z = match z_index {
            Some(v) => v,
            None => self.state.read().await.max_z_index().saturating_add(1),
        };
        let existing_comments = {
            let guard = self.state.read().await;
            guard
                .widgets
                .get(&widget_id)
                .map(|w| w.comments.clone())
                .unwrap_or_default()
        };
        let widget = Widget {
            id: widget_id,
            x,
            y,
            width: width.max(240),
            height: height.max(160),
            z_index: z,
            updated_ts: ts,
            updated_by: self.node_id.clone(),
            kind,
            comments: existing_comments,
        };
        self.apply_and_broadcast(SyncOp::UpsertWidget {
            widget: widget.clone(),
        })
        .await;
        Ok(widget)
    }

    /// Move or resize an existing widget and broadcast to LAN peers.
    pub async fn move_resize_widget(
        &self,
        id: Uuid,
        x: i64,
        y: i64,
        width: u16,
        height: u16,
        z_index: u32,
    ) -> Result<(), BackendError> {
        let ts = self.next_ts()?;
        self.apply_and_broadcast(SyncOp::MoveResizeWidget {
            id,
            x,
            y,
            width: width.max(240),
            height: height.max(160),
            z_index,
            lamport_ts: ts,
            node_id: self.node_id.clone(),
        })
        .await;
        Ok(())
    }

    /// Soft-delete a widget using CRDT tombstone and clean up local PTY if present.
    pub async fn delete_widget(&self, id: Uuid) -> Result<(), BackendError> {
        let _ = self.kill_pty(Some(id)).await;
        if let Ok(mut guard) = self.remote_pty_raw.lock() {
            guard.remove(&id);
        }
        let ts = self.next_ts()?;
        self.apply_and_broadcast(SyncOp::DeleteWidget {
            id,
            lamport_ts: ts,
            node_id: self.node_id.clone(),
        })
        .await;
        Ok(())
    }

    /// Spawn a real local interactive PTY shell and stream coalesced diffs to SSE + LAN peers.
    #[allow(clippy::too_many_arguments)]
    pub async fn spawn_pty(
        self: &Arc<Self>,
        requested_id: Option<Uuid>,
        title: String,
        x: i64,
        y: i64,
        width: u16,
        height: u16,
        rows: u16,
        cols: u16,
    ) -> Result<Widget, BackendError> {
        let widget_id = requested_id.unwrap_or_else(Uuid::new_v4);
        let (pty, notify_rx) = PtyTerminal::spawn(rows, cols, &self.workspace_dir)?;
        let initial_lines = trim_trailing_empty(pty.screen_lines());
        let raw_rx = pty.subscribe_raw();
        let pty_arc = Arc::new(Mutex::new(pty));

        {
            let mut guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            guard.insert(widget_id, Arc::clone(&pty_arc));
        }

        let ts = self.next_ts()?;
        let widget = Widget {
            id: widget_id,
            x,
            y,
            width: width.max(320),
            height: height.max(200),
            z_index: self.state.read().await.max_z_index().saturating_add(1),
            updated_ts: ts,
            updated_by: self.node_id.clone(),
            kind: WidgetKind::Shell {
                title,
                owner_node_id: self.node_id.clone(),
                owner_name: self.user_name.clone(),
                screen_lines: initial_lines,
            },
            comments: Vec::new(),
        };
        self.apply_and_broadcast(SyncOp::UpsertWidget {
            widget: widget.clone(),
        })
        .await;

        self.attach_pty_pumps(widget_id, pty_arc, raw_rx, notify_rx);

        Ok(widget)
    }

    /// Reattach a fresh local PTY process to an existing persisted or orphaned `WidgetKind::Shell`.
    pub async fn spawn_pty_for_existing_widget(
        self: &Arc<Self>,
        widget_id: Uuid,
        rows: u16,
        cols: u16,
    ) -> Result<(), BackendError> {
        {
            let guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            if guard.contains_key(&widget_id) {
                return Ok(());
            }
        }

        let existing = {
            let guard = self.state.read().await;
            guard.widgets.get(&widget_id).cloned()
        };
        let Some(mut widget) = existing else {
            return Err(BackendError::NotFound(format!("widget {widget_id}")));
        };
        let WidgetKind::Shell {
            title: _,
            owner_node_id,
            owner_name,
            screen_lines,
        } = &mut widget.kind
        else {
            return Err(BackendError::NotFound(format!("shell widget {widget_id}")));
        };

        let (pty, notify_rx) = PtyTerminal::spawn(rows, cols, &self.workspace_dir)?;
        let initial_lines = trim_trailing_empty(pty.screen_lines());
        let raw_rx = pty.subscribe_raw();
        let pty_arc = Arc::new(Mutex::new(pty));

        {
            let mut guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            guard.insert(widget_id, Arc::clone(&pty_arc));
        }

        let ts = self.next_ts()?;
        *owner_node_id = self.node_id.clone();
        *owner_name = self.user_name.clone();
        *screen_lines = initial_lines;
        widget.updated_ts = ts;
        widget.updated_by = self.node_id.clone();

        self.apply_and_broadcast(SyncOp::UpsertWidget { widget })
            .await;

        self.attach_pty_pumps(widget_id, pty_arc, raw_rx, notify_rx);
        Ok(())
    }

    fn attach_pty_pumps(
        self: &Arc<Self>,
        widget_id: Uuid,
        pty_arc: Arc<Mutex<PtyTerminal>>,
        mut raw_rx: broadcast::Receiver<Vec<u8>>,
        mut notify_rx: tokio::sync::mpsc::UnboundedReceiver<()>,
    ) {
        // 1. Stream raw ANSI/TrueColor bytes immediately to local `xterm.js` AND all LAN peers
        let raw_tx_events = self.events_tx.clone();
        let raw_peers = self.peers.clone();
        let wid_str = widget_id.to_string();
        tokio::spawn(async move {
            loop {
                match raw_rx.recv().await {
                    Ok(mut chunk) => {
                        while let Ok(more) = raw_rx.try_recv() {
                            chunk.extend_from_slice(&more);
                            if chunk.len() >= 16 * 1024 {
                                break;
                            }
                        }
                        let _ = raw_tx_events.send(BackendEvent::PtyRaw {
                            widget_id: wid_str.clone(),
                            data_b64: encode_base64(&chunk),
                        });
                        raw_peers
                            .broadcast(WireMessage::RemoteShellRaw {
                                widget_id,
                                bytes: chunk,
                            })
                            .await;
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });

        // 2. Forward coalesced `vt100` plain lines to LAN peers (for TUI compatibility & snapshots)
        let bg = Arc::clone(self);
        tokio::spawn(async move {
            let mut last_sent: Vec<String> = Vec::new();
            while notify_rx.recv().await.is_some() {
                tokio::time::sleep(tokio::time::Duration::from_millis(30)).await;
                while notify_rx.try_recv().is_ok() {}

                let lines = match pty_arc.lock() {
                    Ok(guard) => trim_trailing_empty(guard.screen_lines()),
                    Err(_) => break,
                };
                if lines == last_sent {
                    continue;
                }
                last_sent = lines.clone();

                let _ = bg.events_tx.send(BackendEvent::PtyOutput {
                    widget_id: widget_id.to_string(),
                    lines: lines.clone(),
                });

                if let Ok(ts) = bg.next_ts() {
                    let op = SyncOp::ShellOutputUpdate {
                        widget_id,
                        screen_lines: lines,
                        lamport_ts: ts,
                        node_id: bg.node_id.clone(),
                    };
                    // Ephemeral PTY screen sync: update in-memory state + broadcast, NO disk save!
                    bg.state.write().await.apply_op(&op);
                    bg.peers
                        .broadcast(WireMessage::SyncOp {
                            from_node_id: bg.node_id.clone(),
                            op,
                        })
                        .await;
                }
            }
        });
    }

    fn write_local_pty_only(&self, widget_id: Uuid, bytes: &[u8]) -> Result<bool, BackendError> {
        let pty_arc = {
            let guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            guard.get(&widget_id).cloned()
        };
        if let Some(pty_arc) = pty_arc {
            let mut pty = pty_arc.lock().map_err(|_| BackendError::Lock)?;
            pty.write_bytes(bytes)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Write raw UTF-8 / control bytes into a local PTY, forward to the live remote host,
    /// or auto-revive an orphaned persisted shell on first keystroke so no terminal is ever dead.
    pub async fn write_pty_input(
        self: &Arc<Self>,
        widget_id: Uuid,
        bytes: &[u8],
    ) -> Result<(), BackendError> {
        if self.write_local_pty_only(widget_id, bytes)? {
            return Ok(());
        }

        let shell_meta = {
            let guard = self.state.read().await;
            match guard.widgets.get(&widget_id) {
                Some(w) => match &w.kind {
                    WidgetKind::Shell {
                        owner_node_id,
                        owner_name,
                        ..
                    } => Some((owner_node_id.clone(), owner_name.clone())),
                    _ => None,
                },
                None => None,
            }
        };

        let Some((owner_node_id, owner_name)) = shell_meta else {
            return Err(BackendError::NotFound(format!("pty {widget_id}")));
        };

        // Resolve live target peer (by exact node_id first, then by matching user_name if host restarted)
        let target_peer = {
            let peers = self.peer_names.read().await;
            if peers.contains_key(&owner_node_id) {
                Some(owner_node_id)
            } else {
                peers
                    .iter()
                    .find(|(_, uname)| *uname == &owner_name)
                    .map(|(nid, _)| nid.clone())
            }
        };

        if let Some(target) = target_peer {
            self.peers
                .send_to(
                    &target,
                    WireMessage::RemoteShellInput {
                        widget_id,
                        bytes: bytes.to_vec(),
                    },
                )
                .await;
            return Ok(());
        }

        // No live remote host owns this persisted/orphaned shell — auto-revive a local PTY seamlessly!
        self.spawn_pty_for_existing_widget(widget_id, 24, 84)
            .await?;
        let _ = self.write_local_pty_only(widget_id, bytes)?;
        Ok(())
    }

    /// Resize a running local PTY.
    pub fn resize_pty(&self, widget_id: Uuid, rows: u16, cols: u16) -> Result<(), BackendError> {
        let pty_arc = {
            let guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            guard
                .get(&widget_id)
                .cloned()
                .ok_or_else(|| BackendError::NotFound(format!("pty {widget_id}")))?
        };
        let mut pty = pty_arc.lock().map_err(|_| BackendError::Lock)?;
        pty.resize(rows, cols)?;
        Ok(())
    }

    /// Kill a single PTY or all local shared PTYs (`Ctrl+Shift+K` safety kill switch).
    pub async fn kill_pty(&self, widget_id: Option<Uuid>) -> Result<usize, BackendError> {
        let removed_ids: Vec<Uuid> = {
            let mut guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            match widget_id {
                Some(id) => {
                    if let Some(pty_arc) = guard.remove(&id) {
                        if let Ok(mut pty) = pty_arc.lock() {
                            let _ = pty.kill();
                        }
                        vec![id]
                    } else {
                        Vec::new()
                    }
                }
                None => {
                    let ids: Vec<Uuid> = guard.keys().copied().collect();
                    for (_, pty_arc) in guard.drain() {
                        if let Ok(mut pty) = pty_arc.lock() {
                            let _ = pty.kill();
                        }
                    }
                    ids
                }
            }
        };

        for id in &removed_ids {
            if let Ok(ts) = self.next_ts() {
                self.apply_and_broadcast(SyncOp::DeleteWidget {
                    id: *id,
                    lamport_ts: ts,
                    node_id: self.node_id.clone(),
                })
                .await;
            }
        }
        Ok(removed_ids.len())
    }

    /// Broadcast a `@host` shared shell permission request to the room.
    pub async fn request_host_shell(&self) -> Uuid {
        let wid = Uuid::new_v4();
        self.peers
            .broadcast(WireMessage::ShellPermissionRequest {
                requester_id: self.node_id.clone(),
                requester_name: self.user_name.clone(),
                widget_id: wid,
            })
            .await;
        wid
    }

    /// Respond to a guest's `@host` shared shell request; spawns a real host PTY if allowed.
    pub async fn decide_host_shell(
        self: &Arc<Self>,
        requester_id: String,
        requester_name: String,
        widget_id: Uuid,
        allowed: bool,
    ) -> Result<Option<Widget>, BackendError> {
        self.peers
            .send_to(
                &requester_id,
                WireMessage::ShellPermissionDecision {
                    widget_id,
                    allowed,
                    host_node_id: self.node_id.clone(),
                    host_name: self.user_name.clone(),
                },
            )
            .await;

        if allowed {
            let title = format!("shell · @{} ({})", self.user_name, requester_name);
            let widget = self
                .spawn_pty(Some(widget_id), title, 180, 140, 520, 310, 24, 80)
                .await?;
            return Ok(Some(widget));
        }
        Ok(None)
    }

    /// Broadcast ephemeral collaborator cursor, camera viewport, and scroll position.
    #[allow(clippy::too_many_arguments)]
    pub async fn broadcast_presence(
        &self,
        color: String,
        world_x: i64,
        world_y: i64,
        view_cx: i64,
        view_cy: i64,
        view_zoom_permille: u16,
        active_widget_id: Option<Uuid>,
        scroll_permille: u16,
        top_line: u32,
        label: String,
    ) {
        self.peers
            .broadcast(WireMessage::ViewportPresence {
                node_id: self.node_id.clone(),
                user_name: self.user_name.clone(),
                color,
                world_x,
                world_y,
                view_cx,
                view_cy,
                view_zoom_permille,
                active_widget_id,
                scroll_permille,
                top_line,
                label,
            })
            .await;
    }

    /// List real workspace files (non-blocking via `spawn_blocking`, skips heavy build dirs).
    pub async fn list_workspace_files(
        &self,
        rel_dir: &str,
    ) -> Result<Vec<FileEntry>, BackendError> {
        let root = self.workspace_dir.clone();
        let target = if rel_dir.is_empty() || rel_dir == "." {
            root.clone()
        } else {
            root.join(rel_dir)
        };

        let entries =
            tokio::task::spawn_blocking(move || -> Result<Vec<FileEntry>, std::io::Error> {
                let mut out = Vec::new();
                for entry in fs::read_dir(&target)? {
                    let Ok(entry) = entry else { continue };
                    let name = entry.file_name().to_string_lossy().to_string();
                    if matches!(
                        name.as_str(),
                        ".git" | "target" | "node_modules" | "dist" | ".DS_Store"
                    ) || name.ends_with(".tcanvas.tmp")
                    {
                        continue;
                    }
                    let Ok(meta) = entry.metadata() else { continue };
                    let path = entry.path();
                    let rel = path
                        .strip_prefix(&root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(FileEntry {
                        path: rel,
                        name,
                        is_dir: meta.is_dir(),
                        size: if meta.is_dir() { 0 } else { meta.len() },
                    });
                }
                out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
                Ok(out)
            })
            .await
            .map_err(|_| BackendError::Lock)??;

        Ok(entries)
    }

    /// Read a local file via `spawn_blocking` (normalizes CRLF -> LF across Windows/macOS/Linux).
    pub async fn read_local_file(&self, raw_path: &str) -> Result<(String, String), BackendError> {
        let resolved = self.resolve_path(raw_path);
        let rel_display = resolved.strip_prefix(&self.workspace_dir).map_or_else(
            |_| resolved.display().to_string().replace('\\', "/"),
            |p| p.to_string_lossy().replace('\\', "/"),
        );
        let content = tokio::task::spawn_blocking(move || fs::read_to_string(&resolved))
            .await
            .map_err(|_| BackendError::Lock)??;
        let normalized = content.replace("\r\n", "\n");
        Ok((rel_display, normalized))
    }

    /// Atomically write Markdown or Code content back to local disk (`.tmp` + `rename`).
    pub async fn write_local_file(
        &self,
        raw_path: &str,
        content: String,
    ) -> Result<String, BackendError> {
        let resolved = self.resolve_path(raw_path);
        let display = resolved.strip_prefix(&self.workspace_dir).map_or_else(
            |_| resolved.display().to_string(),
            |p| p.to_string_lossy().replace('\\', "/"),
        );
        tokio::task::spawn_blocking(move || -> std::io::Result<()> {
            if let Some(parent) = resolved.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            let tmp_name = format!(
                ".{}.tcanvas.tmp",
                resolved
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
            );
            let tmp_path = resolved.with_file_name(tmp_name);
            fs::write(&tmp_path, content.as_bytes())?;
            fs::rename(&tmp_path, &resolved)?;
            Ok(())
        })
        .await
        .map_err(|_| BackendError::Lock)??;
        Ok(display)
    }

    /// Format Markdown tables using `tcanvas-core`'s unicode-width-aware table formatter (`Ctrl+F`).
    #[must_use]
    pub fn format_markdown(content: &str) -> String {
        let lines: Vec<String> = content.lines().map(String::from).collect();
        format_markdown_tables(&lines).join("\n")
    }

    /// Apply a local [`SyncOp`] to the CRDT state, schedule debounced disk save, and broadcast.
    pub async fn apply_and_broadcast(&self, op: SyncOp) {
        let changed = self.state.write().await.apply_op(&op);
        if changed {
            self.mark_dirty();
        }
        self.peers
            .broadcast(WireMessage::SyncOp {
                from_node_id: self.node_id.clone(),
                op,
            })
            .await;
    }

    /// Return Base64-encoded buffered raw ANSI history (local PTY or cached remote ANSI stream).
    pub fn pty_raw_history_b64(&self, widget_id: Uuid) -> Option<String> {
        if let Ok(guard) = self.ptys.lock() {
            if let Some(pty_arc) = guard.get(&widget_id).cloned() {
                drop(guard);
                let bytes = pty_arc.lock().ok()?.raw_history_bytes();
                return Some(encode_base64(&bytes));
            }
        }
        if let Ok(guard) = self.remote_pty_raw.lock() {
            if let Some(bytes) = guard.get(&widget_id) {
                if !bytes.is_empty() {
                    return Some(encode_base64(bytes));
                }
            }
        }
        None
    }

    /// Add a non-destructive comment to any widget (never modifies file/code/terminal content).
    pub async fn add_comment(
        &self,
        widget_id: Uuid,
        author_color: String,
        anchor: Option<String>,
        body: String,
    ) -> Result<WidgetComment, BackendError> {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let comment = WidgetComment {
            id: Uuid::new_v4(),
            author_id: self.node_id.clone(),
            author_name: self.user_name.clone(),
            author_color,
            anchor,
            body,
            created_at_ms: now_ms,
            resolved: false,
        };
        let ts = self.next_ts()?;
        self.apply_and_broadcast(SyncOp::AddComment {
            widget_id,
            comment: comment.clone(),
            lamport_ts: ts,
            node_id: self.node_id.clone(),
        })
        .await;
        let _ = self.events_tx.send(BackendEvent::CommentAdded {
            widget_id: widget_id.to_string(),
            comment: comment.clone(),
        });
        Ok(comment)
    }

    /// Mark a widget comment as resolved or reopened.
    pub async fn resolve_comment(
        &self,
        widget_id: Uuid,
        comment_id: Uuid,
        resolved: bool,
    ) -> Result<(), BackendError> {
        let ts = self.next_ts()?;
        self.apply_and_broadcast(SyncOp::ResolveComment {
            widget_id,
            comment_id,
            resolved,
            lamport_ts: ts,
            node_id: self.node_id.clone(),
        })
        .await;
        let _ = self.events_tx.send(BackendEvent::CommentResolved {
            widget_id: widget_id.to_string(),
            comment_id: comment_id.to_string(),
            resolved,
        });
        Ok(())
    }

    /// Immediately persist `.tcanvas` atomically on a blocking thread.
    pub async fn save_room_now(&self) -> Result<(), BackendError> {
        let snapshot = self.state.read().await.clone();
        let path = self.room_file.clone();
        tokio::task::spawn_blocking(move || save_atomic(&path, &snapshot))
            .await
            .map_err(|_| BackendError::Lock)??;
        Ok(())
    }

    fn mark_dirty(&self) {
        self.dirty.store(true, Ordering::Release);
    }

    /// Return workspace root directory.
    #[must_use]
    pub fn workspace_dir(&self) -> &Path {
        &self.workspace_dir
    }

    fn resolve_path(&self, raw_path: &str) -> PathBuf {
        let cleaned = raw_path.replace('\\', "/");
        let p = Path::new(&cleaned);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            self.workspace_dir.join(p)
        }
    }

    fn next_ts(&self) -> Result<u64, BackendError> {
        let mut guard = self.clock.lock().map_err(|_| BackendError::Lock)?;
        Ok(guard.tick())
    }
}

/// Detect host OS / environment label (`windows`, `macos`, `wsl`, `linux`).
fn detect_os_kind() -> String {
    #[cfg(target_os = "windows")]
    {
        String::from("windows")
    }
    #[cfg(target_os = "macos")]
    {
        String::from("macos")
    }
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WSL_DISTRO_NAME").is_some()
            || std::env::var_os("WSL_INTEROP").is_some()
        {
            String::from("wsl")
        } else {
            String::from("linux")
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        String::from("unix")
    }
}

/// Detect outbound local LAN IPv4 address without sending any network packets.
fn detect_lan_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|sock| {
            sock.connect("192.0.2.1:80")?;
            sock.local_addr()
        })
        .map_or_else(|_| String::from("127.0.0.1"), |a| a.ip().to_string())
}

fn trim_trailing_empty(mut lines: Vec<String>) -> Vec<String> {
    while lines.len() > 1 && lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines
}

/// Zero-dependency RFC 4648 Base64 encoder for raw PTY ANSI byte chunks.
#[must_use]
pub fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(TABLE[((triple >> 18) & 0x3f) as usize]));
        out.push(char::from(TABLE[((triple >> 12) & 0x3f) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[((triple >> 6) & 0x3f) as usize]));
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[(triple & 0x3f) as usize]));
        } else {
            out.push('=');
        }
    }
    out
}
