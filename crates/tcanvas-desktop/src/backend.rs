use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tcanvas_core::{
    format_markdown_tables, open_room, rasterize_stroke_coords, save_atomic, LamportClock,
    PixelCell, PixelUpdate, RgbColor, RoomState, StrokePoint, SyncOp, VectorStroke, Widget,
    WidgetComment, WidgetKind,
};
use tcanvas_net::{hash_token, NetEvent, PeerManager, WireMessage};
use tcanvas_pty::PtyTerminal;
use thiserror::Error;
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

mod canvas;
mod changes;
mod patch;
mod persistence;
mod presence;
pub(crate) use presence::PRESENCE_PING_INTERVAL;
mod shells;
#[cfg(test)]
mod tests;
pub use patch::{Revision, WidgetChange};
pub(crate) use persistence::FilePatch;
pub use persistence::RecentRooms;
pub use shells::ShellStatus;

/// Normalize display names consistently for CLI flags and browser profiles.
pub fn parse_user_name(raw: &str) -> Result<String, &'static str> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > 24 || raw.chars().any(char::is_control) {
        return Err("昵称需为 1 至 24 个字符，不能包含控制字符");
    }
    Ok(name.to_owned())
}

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
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("metadata: {0}")]
    Metadata(#[from] serde_json::Error),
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

/// Browser participants share one host's files and PTYs, but have their own bylines.
#[derive(Deserialize)]
pub struct BrowserGuest {
    id: Uuid,
    #[serde(deserialize_with = "deserialize_guest_name")]
    name: String,
}

fn deserialize_guest_name<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    parse_user_name(&String::deserialize(d)?).map_err(serde::de::Error::custom)
}

impl BrowserGuest {
    fn participant(self) -> ConnectedPeer {
        ConnectedPeer {
            node_id: format!("web:{}", self.id),
            user_name: self.name,
        }
    }
}

/// Ephemeral cursor, camera viewport, and scroll position of a collaborator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    pub room_file: String,
    pub recent_rooms: Vec<String>,
    pub save_error: Option<String>,
    /// Local node UUID.
    pub node_id: String,
    /// Local user display name.
    pub user_name: String,
    /// Whether this name was explicitly chosen instead of generated at startup.
    pub name_set: bool,
    /// HTTP connection metadata, filled by the bridge for each request.
    #[serde(flatten)]
    pub web: Option<WebAccess>,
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

/// Connection details used to offer the appropriate invite and profile controls.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebAccess {
    /// Whether this request came over loopback.
    pub is_local: bool,
    /// IP address bound by the HTTP listener.
    pub web_bind: String,
    /// Port assigned to the HTTP listener.
    pub web_port: u16,
}

/// Single sparse pixel cell payload for HTTP/SSE canvas synchronization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanvasPixelPayload {
    /// World pixel X coordinate.
    pub x: i64,
    /// World pixel Y coordinate.
    pub y: i64,
    /// Painted RGB color, or `None` when erased/transparent.
    pub color: Option<RgbColor>,
}

pub(super) fn collect_sorted_strokes(state: &RoomState) -> Vec<VectorStroke> {
    state.canvas.sorted_strokes().into_iter().cloned().collect()
}

/// Full hydrated workspace snapshot returned by `GET /api/state`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullStateResponse {
    /// Whether the bridge accepts checked text splices for mounted files.
    #[serde(default)]
    pub file_patches: bool,
    /// One-use subscription to changes made after this snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_ticket: Option<Uuid>,
    pub shell_sessions: HashMap<Uuid, ShellStatus>,
    /// Local node & LAN peer status.
    pub status: BackendStatus,
    /// All active CRDT widgets sorted by `z_index`.
    pub widgets: Vec<Widget>,
    /// Visible background pixels not already represented by Web vector strokes (e.g. from TUI peers).
    #[serde(default)]
    pub pixels: Vec<CanvasPixelPayload>,
    /// All active HD vector strokes sorted deterministically.
    #[serde(default)]
    pub strokes: Vec<VectorStroke>,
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
    /// An atomic group in the bridge's broadcast queue. SSE emits its
    /// individual events in order to preserve the existing wire format.
    Batch {
        events: Vec<BackendEvent>,
    },
    ShellStatus {
        widget_id: Uuid,
        #[serde(flatten)]
        status: ShellStatus,
    },
    RoomSave {
        ok: bool,
        error: Option<String>,
    },
    /// A local or remote node has chosen a new display name.
    NameChanged {
        /// Node whose display name changed.
        node_id: String,
        /// Current display name.
        user_name: String,
    },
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
    /// Full widget, pixel & vector stroke snapshot replaced/merged (e.g. after peer join).
    StateSnapshot {
        /// All active CRDT widgets sorted by `z_index`.
        widgets: Vec<Widget>,
        /// Visible background canvas pixels (e.g. from TUI peers).
        #[serde(default)]
        pixels: Vec<CanvasPixelPayload>,
        /// All active HD vector strokes.
        #[serde(default)]
        strokes: Vec<VectorStroke>,
    },
    /// Batch of background canvas pixels painted or erased.
    PixelsUpdated {
        /// Resolved pixel color updates (`color: null` erases a pixel).
        pixels: Vec<CanvasPixelPayload>,
    },
    /// A vector ink stroke was added or updated.
    StrokeUpsert {
        /// Updated vector stroke.
        stroke: VectorStroke,
    },
    /// A vector ink stroke was deleted via tombstone.
    StrokeDelete {
        /// Deleted stroke UUID.
        id: String,
    },
    /// A widget was created or updated.
    WidgetUpsert {
        /// Updated widget state.
        widget: Widget,
    },
    /// Only the widget content changes. Comments and geometry use independent events.
    WidgetPatch {
        id: Uuid,
        base: Revision,
        revision: Revision,
        change: WidgetChange,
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
    /// Replace the half-open row range of a browser's terminal fallback buffer.
    PtyPatch {
        widget_id: Uuid,
        from: usize,
        to: usize,
        lines: Vec<String>,
    },
    /// Raw ANSI/VT100 byte chunk (Base64 encoded) for native `xterm.js` rendering.
    PtyRaw {
        session_id: String,
        history: bool,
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
    /// Sent only to the newly opened SSE stream, after it starts receiving events.
    PresenceSession {
        session_id: Uuid,
        node_id: String,
        peers: Vec<ConnectedPeer>,
        presences: Vec<PeerPresencePayload>,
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

#[derive(Deserialize)]
pub(crate) struct WidgetUpsertReq {
    #[serde(default)]
    create_only: bool,
    base_content: Option<String>,
    id: Option<Uuid>,
    x: i64,
    y: i64,
    width: u16,
    height: u16,
    z_index: Option<u32>,
    kind: WidgetKind,
}

/// Shared Rust service powering both the local HTTP/SSE bridge and Tauri v2 IPC commands.
pub struct WorkspaceBackend {
    node_id: String,
    name_set: AtomicBool,
    room_token: String,
    tcp_port: u16,
    workspace_dir: PathBuf,
    room_file: PathBuf,
    state: Arc<RwLock<RoomState>>,
    stroke_index: Mutex<canvas::StrokeIndex>,
    clock: Arc<Mutex<LamportClock>>,
    peers: PeerManager,
    peer_names: Arc<RwLock<HashMap<String, String>>>,
    presences: RwLock<presence::PresenceState>,
    synced_widgets: Arc<RwLock<HashSet<Uuid>>>,
    chat_history: Arc<RwLock<Vec<RoomChatMessage>>>,
    ptys: Arc<Mutex<HashMap<Uuid, Arc<Mutex<PtyTerminal>>>>>,
    remote_pty_raw: Arc<Mutex<HashMap<Uuid, tcanvas_pty::RawHistory>>>,
    events_tx: broadcast::Sender<BackendEvent>,
    pending_streams: Mutex<HashMap<Uuid, PendingStream>>,
    dirty: AtomicBool,
    save_lock: tokio::sync::Mutex<()>,
    file_lock: tokio::sync::Mutex<()>,
    save_error: RwLock<Option<String>>,
    recent_rooms: Vec<String>,
    sessions: Mutex<HashMap<Uuid, shells::Session>>,
    exited: Mutex<HashSet<Uuid>>,
    disconnected: Mutex<HashSet<Uuid>>,
}

const EVENT_CAPACITY: usize = 512;
const TICKET_LIFETIME: Duration = Duration::from_secs(15);

struct PendingStream {
    created: tokio::time::Instant,
    receiver: broadcast::Receiver<BackendEvent>,
}

impl WorkspaceBackend {
    fn prepare(
        room_token: String,
        user_name: Option<String>,
        workspace_dir: PathBuf,
        room_file: Option<PathBuf>,
    ) -> Result<(Self, tokio::sync::mpsc::UnboundedReceiver<NetEvent>), BackendError> {
        let node_id = Uuid::new_v4().to_string();
        let name_set = user_name.is_some();
        let user_name = user_name.unwrap_or_else(|| format!("节点-{}", &node_id[..4]));
        let (save_path, loaded) = open_room(&workspace_dir, &room_token, room_file)?;
        let meta = persistence::read_meta(&save_path, &room_token)?;
        let recent_rooms = RecentRooms::record(&workspace_dir, &room_token, &save_path);
        let mut initial_clock = LamportClock::new(&node_id);
        initial_clock.witness(loaded.max_lamport_ts());
        let clock = Arc::new(Mutex::new(initial_clock));
        let stroke_index = Mutex::new(canvas::StrokeIndex::build(&loaded));
        let state = Arc::new(RwLock::new(loaded));

        let token_hash = hash_token(&room_token);
        let (peers, net_rx) = PeerManager::new(&node_id, &user_name, token_hash);
        let (events_tx, _) = broadcast::channel::<BackendEvent>(EVENT_CAPACITY);
        let peer_names = Arc::new(RwLock::new(HashMap::new()));
        let synced_widgets = Arc::new(RwLock::new(HashSet::new()));
        let chat_history = Arc::new(RwLock::new(meta.chat));
        let dirty = AtomicBool::new(!save_path.exists());

        let backend = Self {
            node_id,
            name_set: AtomicBool::new(name_set),
            room_token,
            tcp_port: 0,
            workspace_dir,
            room_file: save_path,
            state,
            stroke_index,
            clock,
            peers,
            peer_names,
            presences: Default::default(),
            synced_widgets,
            chat_history,
            ptys: Arc::new(Mutex::new(HashMap::new())),
            remote_pty_raw: Arc::new(Mutex::new(HashMap::new())),
            events_tx,
            pending_streams: Default::default(),
            dirty,
            save_lock: Default::default(),
            file_lock: Default::default(),
            save_error: Default::default(),
            recent_rooms,
            sessions: Default::default(),
            exited: Mutex::new(meta.exited),
            disconnected: Default::default(),
        };
        Ok((backend, net_rx))
    }

    /// Initialize room state, start LAN UDP discovery & TCP sync, and spawn background tasks.
    pub async fn start(
        room_token: String,
        user_name: Option<String>,
        udp_port: u16,
        workspace_dir: PathBuf,
        room_file: Option<PathBuf>,
        connect_addr: Option<SocketAddr>,
    ) -> Result<Arc<Self>, BackendError> {
        let (mut backend, mut net_rx) =
            Self::prepare(room_token, user_name, workspace_dir, room_file)?;
        backend.tcp_port = backend
            .peers
            .start_lan_services(udp_port, Arc::clone(&backend.state))
            .await?;
        let backend = Arc::new(backend);
        if let Some(addr) = connect_addr {
            let svc = Arc::clone(&backend);
            tokio::spawn(async move {
                if let Err(e) = svc.connect_peer(addr).await {
                    eprintln!("Peer connection failed: {e}");
                }
            });
        }

        // Restored shells start as read-only snapshots. Only a live host may announce a session.
        // 1. Pump `tcanvas-net` NetEvents into CRDT state and SSE stream
        let bg = Arc::clone(&backend);
        tokio::spawn(async move {
            while let Some(ev) = net_rx.recv().await {
                bg.handle_net_event(ev).await;
            }
        });

        backend.start_presence_expiry();
        // 2. Non-blocking debounced `.tcanvas` background persistence (1s interval via spawn_blocking)
        let persist_bg = Arc::clone(&backend);
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(tokio::time::Duration::from_millis(1000));
            loop {
                ticker.tick().await;
                if persist_bg.dirty.load(Ordering::Acquire) {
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

                self.reconnect_sessions(&node_id).await;
                self.send_sessions(&node_id).await;
                let messages: Vec<_> = self
                    .chat_history
                    .read()
                    .await
                    .iter()
                    .filter_map(RoomChatMessage::wire)
                    .collect();
                if !messages.is_empty() {
                    self.peers
                        .send_to(&node_id, WireMessage::ChatHistory { messages })
                        .await;
                }
            }
            NetEvent::PeerDisconnected { node_id } => {
                self.peer_names.write().await.remove(&node_id);
                self.remove_remote_presences(&node_id, None).await;
                self.disconnect_sessions(&node_id).await;
                let _ = self
                    .events_tx
                    .send(BackendEvent::PeerDisconnected { node_id });
            }
            NetEvent::Message { from_node_id, msg } => match msg {
                WireMessage::FullStateSnapshot { state: doc, .. } => {
                    self.merge_snapshot(doc.into_state()).await;
                }
                WireMessage::SyncOp { op, .. } => {
                    if let SyncOp::ShellOutputUpdate { widget_id, .. } = &op {
                        if !self.owned_by(*widget_id, &from_node_id).await {
                            return;
                        }
                    }
                    let _ = self.commit(op, false, None).await;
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
                    self.receive_presence(&from_node_id, presence).await;
                }
                WireMessage::PresenceLeft { node_id } => {
                    self.remove_remote_presences(&from_node_id, Some(&node_id))
                        .await;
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
                WireMessage::ShellSession {
                    widget_id,
                    session_id,
                    active,
                } => {
                    self.remote_status(widget_id, &from_node_id, session_id, active)
                        .await;
                }
                WireMessage::RemoteShellInputV2 {
                    widget_id,
                    session_id,
                    bytes,
                } => {
                    if self.match_session(widget_id, &self.node_id, &session_id) {
                        let _ = self.write_local_pty_only(widget_id, &bytes);
                    }
                }
                WireMessage::RemoteShellRawV2 {
                    widget_id,
                    session_id,
                    bytes,
                    history,
                } => {
                    self.remote_bytes(widget_id, &from_node_id, &session_id, &bytes, history);
                }
                // Legacy streams have no session identity. A snapshot must never receive keystrokes.
                WireMessage::RemoteShellInput { .. } | WireMessage::RemoteShellRaw { .. } => {}
                WireMessage::ChatHistory { messages } => {
                    for msg in messages {
                        self.accept_chat(msg).await;
                    }
                }
                msg @ WireMessage::ChatMessage { .. } => self.accept_chat(msg).await,
                WireMessage::Heartbeat {
                    user_name: Some(name),
                    ..
                } => {
                    let Ok(user_name) = parse_user_name(&name) else {
                        return;
                    };
                    {
                        let mut names = self.peer_names.write().await;
                        let Some(old) = names.get_mut(&from_node_id) else {
                            return;
                        };
                        if *old == user_name {
                            return;
                        }
                        old.clone_from(&user_name);
                    }
                    self.rename_presence(&from_node_id, &user_name).await;
                    let _ = self.events_tx.send(BackendEvent::NameChanged {
                        node_id: from_node_id,
                        user_name,
                    });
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

    // Subscribe under the same state read lock as /api/state. Each receiver
    // references the existing broadcast ring, without copying the room or log.
    fn reserve_events(&self) -> Option<Uuid> {
        let mut pending = self.pending_streams.lock().ok()?;
        if pending.len() >= 64 {
            return None;
        }
        let ticket = Uuid::new_v4();
        pending.insert(
            ticket,
            PendingStream {
                created: tokio::time::Instant::now(),
                receiver: self.subscribe(),
            },
        );
        Some(ticket)
    }

    fn expire_stream_tickets(&self) {
        if let Ok(mut pending) = self.pending_streams.lock() {
            pending.retain(|_, slot| slot.created.elapsed() < TICKET_LIFETIME);
        }
    }

    pub(crate) async fn subscribe_events(
        &self,
        ticket: Option<Uuid>,
    ) -> (broadcast::Receiver<BackendEvent>, Vec<BackendEvent>) {
        if let Some(slot) = ticket.and_then(|key| self.pending_streams.lock().ok()?.remove(&key)) {
            if slot.created.elapsed() < TICKET_LIFETIME && slot.receiver.len() <= EVENT_CAPACITY {
                return (slot.receiver, Vec::new());
            }
        }
        // Older clients, expired/reused tickets and lagged readers resync.
        self.subscribe_with_snapshot().await
    }

    pub fn matches_room(&self, token: &str) -> bool {
        self.room_token == token
    }

    pub async fn subscribe_with_snapshot(
        &self,
    ) -> (broadcast::Receiver<BackendEvent>, Vec<BackendEvent>) {
        let state = self.state.read().await;
        let rx = self.subscribe();
        let widgets: Vec<_> = state.sorted_widgets().into_iter().cloned().collect();
        let pixels = self.visible_pixels(&state);
        let strokes = collect_sorted_strokes(&state);
        let sessions = self.shell_statuses(&widgets);
        let mut initial = vec![BackendEvent::StateSnapshot {
            widgets,
            pixels,
            strokes,
        }];
        initial.extend(
            sessions
                .into_iter()
                .map(|(widget_id, status)| BackendEvent::ShellStatus { widget_id, status }),
        );
        (rx, initial)
    }

    /// Rename this node without reconnecting or rewriting historical messages.
    pub async fn set_user_name(&self, user_name: String) -> Result<(), BackendError> {
        self.peers.set_user_name(user_name.clone()).await;
        self.name_set.store(true, Ordering::Release);
        self.rename_presence(&self.node_id, &user_name).await;
        let _ = self.events_tx.send(BackendEvent::NameChanged {
            node_id: self.node_id.clone(),
            user_name: user_name.clone(),
        });

        // Only update shells hosted by this node, even if two peers share a name.
        let owned = {
            let state = self.state.read().await;
            state
                .widgets
                .values()
                .filter(|w| {
                    matches!(&w.kind,
                        WidgetKind::Shell { owner_node_id, owner_name, .. }
                            if owner_node_id == &self.node_id && owner_name != &user_name
                    )
                })
                .cloned()
                .collect::<Vec<_>>()
        };
        for mut widget in owned {
            if let WidgetKind::Shell { owner_name, .. } = &mut widget.kind {
                owner_name.clone_from(&user_name);
            }
            widget.updated_ts = self.next_ts()?;
            widget.updated_by.clone_from(&self.node_id);
            self.apply_and_broadcast(SyncOp::UpsertWidget { widget })
                .await?;
        }
        Ok(())
    }

    async fn connected_peers(&self) -> Vec<ConnectedPeer> {
        self.peer_names
            .read()
            .await
            .iter()
            .map(|(node_id, user_name)| ConnectedPeer {
                node_id: node_id.clone(),
                user_name: user_name.clone(),
            })
            .collect()
    }

    /// Return current status and connected LAN peers.
    pub async fn status(&self) -> BackendStatus {
        let peers = self.connected_peers().await;
        BackendStatus {
            room_file: self.room_file.display().to_string(),
            recent_rooms: self.recent_rooms.clone(),
            save_error: self.save_error.read().await.clone(),
            node_id: self.node_id.clone(),
            user_name: self.peers.user_name(),
            name_set: self.name_set.load(Ordering::Acquire),
            web: None,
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
        self.snapshot_for_browser(false).await
    }

    pub(crate) async fn snapshot_for_browser(&self, subscribe: bool) -> FullStateResponse {
        let status = self.status().await;
        let (event_ticket, widgets, pixels, strokes) = {
            let guard = self.state.read().await;
            (
                if subscribe {
                    self.reserve_events()
                } else {
                    None
                },
                guard
                    .sorted_widgets()
                    .into_iter()
                    .cloned()
                    .collect::<Vec<_>>(),
                self.visible_pixels(&guard),
                collect_sorted_strokes(&guard),
            )
        };
        let presences = self.current_presences().await;
        let chat_messages = self.chat_history.read().await.clone();
        let synced_widget_ids = self
            .synced_widgets
            .read()
            .await
            .iter()
            .map(ToString::to_string)
            .collect();
        FullStateResponse {
            file_patches: true,
            event_ticket,
            shell_sessions: self.shell_statuses(&widgets),
            status,
            widgets,
            pixels,
            strokes,
            presences,
            chat_messages,
            synced_widget_ids,
        }
    }

    fn participant(&self, guest: Option<BrowserGuest>) -> ConnectedPeer {
        guest
            .map(BrowserGuest::participant)
            .unwrap_or_else(|| ConnectedPeer {
                node_id: self.node_id.clone(),
                user_name: self.peers.user_name(),
            })
    }

    /// Toggle room-wide synchronized scrolling for a widget and broadcast to all peers.
    pub async fn set_widget_sync_mode(
        &self,
        widget_id: Uuid,
        enabled: bool,
        guest: Option<BrowserGuest>,
    ) {
        {
            let mut guard = self.synced_widgets.write().await;
            if enabled {
                guard.insert(widget_id);
            } else {
                guard.remove(&widget_id);
            }
        }
        let by_name = self.participant(guest).user_name;
        let _ = self.events_tx.send(BackendEvent::WidgetSyncMode {
            widget_id: widget_id.to_string(),
            enabled,
            by_name: by_name.clone(),
        });
        self.peers
            .broadcast(WireMessage::WidgetSyncMode {
                widget_id,
                enabled,
                by_name,
            })
            .await;
    }

    /// Broadcast a room-wide P2P chat message to all LAN peers.
    pub async fn send_chat(
        &self,
        sender_color: String,
        body: String,
        guest: Option<BrowserGuest>,
    ) -> RoomChatMessage {
        let sender = self.participant(guest);
        let id = Uuid::new_v4();
        let sent_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let msg = RoomChatMessage {
            id: id.to_string(),
            sender_id: sender.node_id,
            sender_name: sender.user_name,
            sender_color: sender_color.clone(),
            body: body.clone(),
            sent_at_ms,
        };
        self.push_chat_message(msg.clone()).await;
        self.peers
            .broadcast(WireMessage::ChatMessage {
                id,
                sender_id: msg.sender_id.clone(),
                sender_name: msg.sender_name.clone(),
                sender_color,
                body,
                sent_at_ms,
            })
            .await;
        msg
    }

    async fn accept_chat(&self, msg: WireMessage) {
        if let WireMessage::ChatMessage {
            id,
            sender_id,
            sender_name,
            sender_color,
            body,
            sent_at_ms,
        } = msg
        {
            self.push_chat_message(RoomChatMessage {
                id: id.to_string(),
                sender_id,
                sender_name,
                sender_color,
                body,
                sent_at_ms,
            })
            .await;
        }
    }

    async fn push_chat_message(&self, msg: RoomChatMessage) {
        let mut hist = self.chat_history.write().await;
        if hist.iter().any(|m| m.id == msg.id) {
            return;
        }
        hist.push(msg.clone());
        hist.sort_by(|a, b| (a.sent_at_ms, &a.id).cmp(&(b.sent_at_ms, &b.id)));
        self.mark_dirty();
        let _ = self
            .events_tx
            .send(BackendEvent::ChatMessage { message: msg });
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
        base_content: Option<String>,
    ) -> Result<Widget, BackendError> {
        self.save_widget(WidgetUpsertReq {
            id,
            x,
            y,
            width,
            height,
            z_index,
            kind,
            base_content,
            create_only: false,
        })
        .await
    }

    pub(crate) async fn save_widget(
        &self,
        request: WidgetUpsertReq,
    ) -> Result<Widget, BackendError> {
        let WidgetUpsertReq {
            id,
            x,
            y,
            width,
            height,
            z_index,
            kind,
            base_content,
            create_only,
        } = request;
        let widget_id = id.unwrap_or_else(Uuid::new_v4);
        let ts = self.next_ts()?;
        let z = match z_index {
            Some(v) => v,
            None => self.state.read().await.max_z_index().saturating_add(1),
        };
        if matches!(kind, WidgetKind::Shell { .. }) {
            return Err(BackendError::Conflict(
                "create terminals via PTY spawn".into(),
            ));
        }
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
            comments: Vec::new(),
        };
        if create_only {
            // The POST may be retried after a lost reply. Never turn a replayed
            // create into an update to someone else's newer content.
            let mut state = self.state.write().await;
            if let Some(current) = state.widgets.get(&widget_id) {
                if current.kind == widget.kind {
                    return Ok(current.clone());
                }
                return Err(BackendError::Conflict("widget already exists".into()));
            }
            self.commit_locked(&mut state, SyncOp::UpsertWidget { widget }, true, None)
                .await?;
            return state
                .widgets
                .get(&widget_id)
                .cloned()
                .ok_or_else(|| BackendError::Conflict("widget no longer available".into()));
        }
        self.commit(
            SyncOp::UpsertWidget { widget },
            true,
            base_content.as_deref(),
        )
        .await?
        .ok_or_else(|| BackendError::Conflict("widget no longer available".into()))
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
        .await?;
        Ok(())
    }

    /// Closing a window removes it for everyone, including the actual PTY host.
    pub async fn delete_widget(&self, id: Uuid) -> Result<(), BackendError> {
        let ts = self.next_ts()?;
        self.apply_and_broadcast(SyncOp::DeleteWidget {
            id,
            lamport_ts: ts,
            node_id: self.node_id.clone(),
        })
        .await?;
        Ok(())
    }

    /// Broadcast a `@host` shared shell permission request to the room.
    pub async fn request_host_shell(&self) -> Uuid {
        let wid = Uuid::new_v4();
        self.peers
            .broadcast(WireMessage::ShellPermissionRequest {
                requester_id: self.node_id.clone(),
                requester_name: self.peers.user_name(),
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
                    host_name: self.peers.user_name(),
                },
            )
            .await;

        if allowed {
            let title = format!("shell · @{} ({})", self.peers.user_name(), requester_name);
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
        guest: Option<BrowserGuest>,
        session_id: Option<Uuid>,
        seq: Option<u64>,
        idle: bool,
        fast_heartbeat: bool,
    ) {
        let author = self.participant(guest);
        let presence = PeerPresencePayload {
            node_id: author.node_id.clone(),
            user_name: author.user_name.clone(),
            color: color.clone(),
            world_x,
            world_y,
            view_cx,
            view_cy,
            view_zoom_permille,
            active_widget_id: active_widget_id.map(|id| id.to_string()),
            scroll_permille,
            top_line,
            label: label.clone(),
        };
        // Serialize send and close so a late POST cannot resurrect a closed tab.
        let mut state = self.presences.write().await;
        if let Some(id) = session_id {
            if !state.accept(id, &presence, seq, idle, fast_heartbeat) {
                return;
            }
        }
        // Other browsers on this bridge do not receive our outgoing P2P packets.
        self.publish_presence(&mut state, &self.node_id, session_id, presence);
        self.peers
            .broadcast(WireMessage::ViewportPresence {
                node_id: author.node_id,
                user_name: author.user_name,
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
                        || name == ".tcanvas-recent.json"
                        || name.ends_with(".tcanvas.meta.json")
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

    /// Format Markdown tables using `tcanvas-core`'s unicode-width-aware table formatter (`Ctrl+F`).
    #[must_use]
    pub fn format_markdown(content: &str) -> String {
        let lines: Vec<String> = content.split('\n').map(String::from).collect();
        format_markdown_tables(&lines).join("\n")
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
        let bytes = self.remote_pty_raw.lock().ok()?.get(&widget_id)?.snapshot();
        (!bytes.is_empty()).then(|| encode_base64(&bytes))
    }

    /// Add a non-destructive comment to any widget (never modifies file/code/terminal content).
    pub async fn add_comment(
        &self,
        widget_id: Uuid,
        author_color: String,
        anchor: Option<String>,
        body: String,
        guest: Option<BrowserGuest>,
    ) -> Result<WidgetComment, BackendError> {
        let author = self.participant(guest);
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let comment = WidgetComment {
            id: Uuid::new_v4(),
            author_id: author.node_id,
            author_name: author.user_name,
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
        .await?;
        Ok(comment)
    }

    /// Paint or erase a batch of background canvas pixels via CRDT LWW merge.
    pub async fn set_pixels_batch(
        &self,
        updates: Vec<CanvasPixelPayload>,
    ) -> Result<(), BackendError> {
        if updates.is_empty() {
            return Ok(());
        }
        let ts = self.next_ts()?;
        let pixels = updates
            .into_iter()
            .map(|p| PixelUpdate {
                x: p.x,
                y: p.y,
                cell: PixelCell {
                    color: p.color,
                    lamport_ts: ts,
                    node_id: self.node_id.clone(),
                },
            })
            .collect();
        self.apply_and_broadcast(SyncOp::SetPixelsBatch { pixels })
            .await
    }

    /// Add or update a smooth HD vector stroke and rasterize it into TUI pixels for cross-client sync.
    pub async fn upsert_stroke(
        &self,
        id: Option<Uuid>,
        color: RgbColor,
        width10: u16,
        points: Vec<StrokePoint>,
    ) -> Result<VectorStroke, BackendError> {
        let ts = self.next_ts()?;
        let stroke = VectorStroke {
            id: id.unwrap_or_else(Uuid::new_v4),
            color,
            width10: width10.clamp(10, 400),
            points,
            updated_ts: ts,
            updated_by: self.node_id.clone(),
        };
        self.commit_ink(canvas::Ink::Draw(stroke.clone())).await?;
        Ok(stroke)
    }

    /// Delete a vector stroke and reconcile its rasterized TUI pixels.
    pub async fn delete_stroke(&self, id: Uuid) -> Result<(), BackendError> {
        self.commit_ink(canvas::Ink::Erase(id)).await
    }

    /// Clear the drawing as a single local change while preserving P2P tombstones.
    pub async fn clear_canvas_pixels(&self) -> Result<(), BackendError> {
        self.commit_ink(canvas::Ink::Clear).await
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
        .await?;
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
