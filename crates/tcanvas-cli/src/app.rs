use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tcanvas_core::{
    bresenham_line, format_markdown_tables, save_atomic, BgTheme, LamportClock, PixelCell,
    PixelUpdate, RemoteCursor, RgbColor, RoomState, SyncOp, Viewport, Widget, WidgetKind,
};
use tcanvas_net::{NetEvent, PeerManager, WireMessage};
use tcanvas_pty::PtyTerminal;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;

/// Strict Vim-style modal state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    /// Default navigation, window management, and `:` command mode.
    Command,
    /// Infinite 2D pixel painting/erasing mode.
    Canvas,
    /// Floating Markdown/Code text editor mode.
    Text,
    /// Embedded interactive PTY shell mode.
    Shell,
}

pub enum PtyEvent {
    Screen(Uuid),
    Exited(Uuid),
}

impl AppMode {
    /// Label displayed in the bottom status bar.
    #[must_use]
    pub const fn banner(self) -> &'static str {
        match self {
            Self::Command => "-- COMMAND --",
            Self::Canvas => "-- CANVAS --",
            Self::Text => "-- TEXT --",
            Self::Shell => "-- SHELL --",
        }
    }
}

/// Active mouse drag operation in Command mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragState {
    /// Dragging a widget's title bar to move it.
    Move {
        widget_id: Uuid,
        start_mouse_x: u16,
        start_mouse_y: u16,
        orig_x: i64,
        orig_y: i64,
    },
    /// Dragging a widget's bottom-right `◢` handle to resize it.
    Resize {
        widget_id: Uuid,
        start_mouse_x: u16,
        start_mouse_y: u16,
        orig_w: u16,
        orig_h: u16,
    },
}

/// Pending host-side authorization request from a remote peer (`:new shell @host`).
#[derive(Debug, Clone)]
pub struct PendingShellRequest {
    /// Requesting peer's node ID.
    pub requester_id: String,
    /// Requesting peer's display name.
    pub requester_name: String,
    /// Proposed widget ID.
    pub widget_id: Uuid,
}

/// Central TUI application state coordinating CRDTs, P2P sync, PTYs, and modal UI.
pub struct App {
    /// Local peer node ID.
    pub node_id: String,
    /// Local user display name.
    pub user_name: String,
    /// Replicated room state (shared with network attach handler).
    pub state: Arc<RwLock<RoomState>>,
    /// Local Lamport clock.
    pub clock: LamportClock,
    /// P2P peer manager.
    pub peer_manager: PeerManager,
    /// Current Vim modal state.
    pub mode: AppMode,
    /// Infinite canvas viewport offset.
    pub viewport: Viewport,
    /// Active brush color.
    pub brush_color: RgbColor,
    /// Active brush size (`1..=3`).
    pub brush_size: u8,
    /// Canvas background theme.
    pub bg_theme: BgTheme,
    /// Currently selected floating widget.
    pub selected_widget: Option<Uuid>,
    /// Active `:` command buffer (`Some(...)` when typing a command).
    pub command_input: Option<String>,
    /// Transient status/error message shown in the bottom bar.
    pub status_message: String,
    /// Last known terminal viewport size `(cols, rows)`.
    pub screen_size: (u16, u16),
    /// Remote peer cursors keyed by `node_id`.
    pub remote_cursors: HashMap<String, RemoteCursor>,
    /// Local PTY instances keyed by widget ID.
    pub local_ptys: HashMap<Uuid, PtyTerminal>,
    /// Live process identity is ephemeral. A restored window alone is read-only.
    pub sessions: HashMap<Uuid, (String, String)>,
    /// Formerly live remote sessions whose host connection was lost.
    pub offline_shells: HashSet<Uuid>,
    pub pty_notify_tx: mpsc::UnboundedSender<PtyEvent>,
    /// Active mouse drag state in Command mode.
    pub drag: Option<DragState>,
    /// Last painted cell coordinate `(world_col, world_cell_row)` during Canvas drag.
    pub last_drag_pos: Option<(i64, i64)>,
    /// Pending host shell authorization prompt.
    pub pending_shell_auth: Option<PendingShellRequest>,
    /// Timestamp of the last `Esc` press for double-Esc detection in Shell mode.
    pub last_esc_at: Option<Instant>,
    /// Local persistence path.
    pub save_path: PathBuf,
    /// Whether unsaved changes exist for debounced background save.
    pub dirty: bool,
    /// Last modification timestamp for debounced save.
    pub last_dirty_at: Instant,
    dirty_since: Instant,
    retry_at: Option<Instant>,
    /// Set to `true` to exit cleanly.
    pub should_quit: bool,
    /// Launch working directory for spawning local PTYs.
    pub launch_cwd: PathBuf,
}

impl App {
    /// Construct a new [`App`] instance.
    #[allow(clippy::too_many_arguments)]
    pub async fn new(
        node_id: String,
        user_name: String,
        state: Arc<RwLock<RoomState>>,
        peer_manager: PeerManager,
        save_path: PathBuf,
        launch_cwd: PathBuf,
        pty_notify_tx: mpsc::UnboundedSender<PtyEvent>,
    ) -> Self {
        let mut clock = LamportClock::new(node_id.clone());
        clock.witness(state.read().await.max_lamport_ts());
        Self {
            node_id,
            user_name,
            state,
            clock,
            peer_manager,
            mode: AppMode::Command,
            viewport: Viewport::default(),
            brush_color: RgbColor::preset(1),
            brush_size: 1,
            bg_theme: BgTheme::Dark,
            selected_widget: None,
            command_input: None,
            status_message: String::from("':' commands | 'c' canvas | Tab select widget"),
            screen_size: (100, 32),
            remote_cursors: HashMap::new(),
            local_ptys: HashMap::new(),
            sessions: HashMap::new(),
            offline_shells: HashSet::new(),
            pty_notify_tx,
            drag: None,
            last_drag_pos: None,
            pending_shell_auth: None,
            last_esc_at: None,
            save_path,
            dirty: false,
            last_dirty_at: Instant::now(),
            dirty_since: Instant::now(),
            retry_at: None,
            should_quit: false,
            launch_cwd,
        }
    }

    /// Mark state dirty for debounced disk persistence.
    pub fn mark_dirty(&mut self) {
        if !self.dirty {
            self.dirty_since = Instant::now();
        }
        self.dirty = true;
        self.last_dirty_at = Instant::now();
    }

    /// Continuous output must not postpone persistence indefinitely.
    pub fn save_due(&self, now: Instant) -> bool {
        self.dirty
            && self.retry_at.is_none_or(|retry| now >= retry)
            && (now.duration_since(self.last_dirty_at) >= Duration::from_millis(800)
                || now.duration_since(self.dirty_since) >= Duration::from_secs(2))
    }

    /// Apply a local [`SyncOp`], mark dirty, and broadcast to all peers.
    pub async fn emit_op(&mut self, op: SyncOp) {
        if !self.state.write().await.apply_op(&op) {
            return;
        }
        if let SyncOp::DeleteWidget { id, .. } = &op {
            self.stop_shell(*id).await;
        }
        self.mark_dirty();
        self.peer_manager
            .broadcast(WireMessage::SyncOp {
                from_node_id: self.node_id.clone(),
                op,
            })
            .await;
    }

    /// Paint or erase a continuous stroke from `from` to `to` in 1:1 square pixel
    /// coordinates `(square_x, square_y)` using Bresenham line interpolation.
    ///
    /// Because terminal cells have a ~1:2 width-to-height ratio, each logical square pixel
    /// occupies 2 columns (`2*x..=2*x+1`) by 1 row (`2*y..=2*y+1` half-block sub-pixels),
    /// rendering as a true 1:1 square (`██`) with uniform horizontal/vertical stroke width.
    pub async fn paint_stroke(&mut self, from: Option<(i64, i64)>, to: (i64, i64), erase: bool) {
        let (x0, y0) = from.unwrap_or(to);
        let (x1, y1) = to;
        let ts = self.clock.tick();
        let color = if erase { None } else { Some(self.brush_color) };
        let size = i64::from(self.brush_size.clamp(1, 3));

        let squares = bresenham_line(x0, y0, x1, y1);
        let cap = squares.len() * (size as usize) * (size as usize) * 4;
        let mut seen = HashSet::with_capacity(cap);
        let mut pixels = Vec::with_capacity(cap);

        for (sx, sy) in squares {
            for dy in 0..size {
                let py_top = (sy + dy).saturating_mul(2);
                let py_bot = py_top.saturating_add(1);
                for dx in 0..size {
                    let px_left = (sx + dx).saturating_mul(2);
                    let px_right = px_left.saturating_add(1);
                    for px in [px_left, px_right] {
                        for py in [py_top, py_bot] {
                            if seen.insert((px, py)) {
                                pixels.push(PixelUpdate {
                                    x: px,
                                    y: py,
                                    cell: PixelCell {
                                        color,
                                        lamport_ts: ts,
                                        node_id: self.node_id.clone(),
                                    },
                                });
                            }
                        }
                    }
                }
            }
        }
        self.emit_op(SyncOp::SetPixelsBatch { pixels }).await;
    }

    /// Broadcast local cursor position to peers.
    pub async fn broadcast_cursor(&self, world_x: i64, world_y: i64) {
        let op = SyncOp::CursorMove {
            node_id: self.node_id.clone(),
            user_name: self.user_name.clone(),
            x: world_x,
            y: world_y,
            color: self.brush_color,
        };
        self.peer_manager
            .broadcast(WireMessage::SyncOp {
                from_node_id: self.node_id.clone(),
                op,
            })
            .await;
    }

    /// Spawn a floating Text widget at the center of the current viewport.
    pub async fn spawn_text_widget(&mut self, title: String) {
        let ts = self.clock.tick();
        let (cols, rows) = self.screen_size;
        let w = 44u16.min(cols.saturating_sub(4)).max(20);
        let h = 14u16.min(rows.saturating_sub(4)).max(6);
        let x = self.viewport.offset_x + i64::from(cols.saturating_sub(w) / 2);
        let y = (self.viewport.offset_y / 2) + i64::from(rows.saturating_sub(h) / 2);
        let z = self.state.read().await.max_z_index().saturating_add(1);
        let id = Uuid::new_v4();
        let widget = Widget {
            id,
            x,
            y,
            width: w,
            height: h,
            z_index: z,
            updated_ts: ts,
            updated_by: self.node_id.clone(),
            kind: WidgetKind::Text {
                title,
                file_path: None,
                lines: vec![String::new()],
                cursor_row: 0,
                cursor_col: 0,
            },
            comments: Vec::new(),
        };
        self.selected_widget = Some(id);
        self.emit_op(SyncOp::UpsertWidget { widget }).await;
    }

    /// Spawn a local interactive PTY shell widget and attach its output reader.
    pub async fn spawn_local_shell(&mut self, widget_id: Uuid, title: String, owner_name: String) {
        {
            let state = self.state.read().await;
            if state.widgets.contains_key(&widget_id)
                || state.deleted_widgets.contains_key(&widget_id)
            {
                self.status_message = "Choose a new shell window ID".into();
                return;
            }
        }
        let (cols, rows) = self.screen_size;
        let w = 56u16.min(cols.saturating_sub(4)).max(24);
        let h = 16u16.min(rows.saturating_sub(4)).max(8);
        let x = self.viewport.offset_x + i64::from(cols.saturating_sub(w) / 2);
        let y = (self.viewport.offset_y / 2) + i64::from(rows.saturating_sub(h) / 2);

        match PtyTerminal::spawn(h.saturating_sub(2), w.saturating_sub(2), &self.launch_cwd) {
            Ok((pty, mut notify_rx)) => {
                let tx = self.pty_notify_tx.clone();
                tokio::spawn(async move {
                    while notify_rx.recv().await.is_some() {
                        while notify_rx.try_recv().is_ok() {}
                        if tx.send(PtyEvent::Screen(widget_id)).is_err() {
                            return;
                        }
                        tokio::time::sleep(Duration::from_millis(30)).await;
                    }
                    let _ = tx.send(PtyEvent::Exited(widget_id));
                });
                let screen_lines = pty.screen_lines();
                self.local_ptys.insert(widget_id, pty);

                let ts = self.clock.tick();
                let z = self.state.read().await.max_z_index().saturating_add(1);
                let widget = Widget {
                    id: widget_id,
                    x,
                    y,
                    width: w,
                    height: h,
                    z_index: z,
                    updated_ts: ts,
                    updated_by: self.node_id.clone(),
                    kind: WidgetKind::Shell {
                        title,
                        owner_node_id: self.node_id.clone(),
                        owner_name,
                        screen_lines,
                    },
                    comments: Vec::new(),
                };
                self.selected_widget = Some(widget_id);
                self.emit_op(SyncOp::UpsertWidget { widget }).await;
                let session_id = Uuid::new_v4().to_string();
                self.sessions
                    .insert(widget_id, (self.node_id.clone(), session_id.clone()));
                self.peer_manager
                    .broadcast(WireMessage::ShellSession {
                        widget_id,
                        session_id,
                        active: true,
                    })
                    .await;
            }
            Err(err) => {
                self.status_message = format!("Failed to spawn PTY: {err}");
            }
        }
    }

    /// Refresh a local PTY's screen buffer and broadcast `ShellOutputUpdate`.
    pub async fn sync_pty_screen(&mut self, widget_id: Uuid) {
        let Some(pty) = self.local_ptys.get(&widget_id) else {
            return;
        };
        let Some(screen_lines) = pty.changed_screen_lines() else {
            return;
        };
        if !matches!(self.state.read().await.widgets.get(&widget_id).map(|w|&w.kind),
            Some(WidgetKind::Shell{owner_node_id,screen_lines: prior,..})
             if *owner_node_id==self.node_id && *prior!=screen_lines)
        {
            return;
        }
        let ts = self.clock.tick();
        self.emit_op(SyncOp::ShellOutputUpdate {
            widget_id,
            screen_lines,
            lamport_ts: ts,
            node_id: self.node_id.clone(),
        })
        .await;
    }

    /// End the process without deleting its screen snapshot.
    pub async fn stop_shell(&mut self, id: Uuid) {
        self.offline_shells.remove(&id);
        if let Some(mut pty) = self.local_ptys.remove(&id) {
            let _ = pty.kill();
        }
        if let Some((owner, session_id)) = self.sessions.remove(&id) {
            if owner == self.node_id {
                self.peer_manager
                    .broadcast(WireMessage::ShellSession {
                        widget_id: id,
                        session_id,
                        active: false,
                    })
                    .await;
            }
        }
        if self.selected_widget == Some(id) && self.mode == AppMode::Shell {
            self.mode = AppMode::Command;
            self.status_message =
                "Shell ended. Snapshot is read-only. Use :new shell to start another.".into();
        }
    }

    /// Terminate all locally hosted PTY shells (`Ctrl+K`).
    pub async fn kill_all_local_shells(&mut self) {
        let ids: Vec<Uuid> = self.local_ptys.keys().copied().collect();
        for id in ids {
            self.sync_pty_screen(id).await;
            self.stop_shell(id).await;
        }
        self.status_message = String::from("Terminated all local shared shells.");
    }

    /// Execute a `:` command string entered in Command mode.
    pub async fn execute_command(&mut self, raw: &str) {
        let cmd = raw.trim();
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            return;
        }
        match parts[0] {
            "canvas" => {
                self.mode = AppMode::Canvas;
                self.status_message =
                    String::from("Canvas mode: Left-drag paint, Right-drag erase, 1-8 colors");
            }
            "new" => match parts.get(1).copied() {
                Some("text") => {
                    let title = if parts.len() > 2 {
                        parts[2..].join(" ")
                    } else {
                        String::from("Markdown Note")
                    };
                    self.spawn_text_widget(title).await;
                    self.status_message =
                        String::from("Spawned Text widget (press Enter/i to edit)");
                }
                Some("shell") => {
                    if parts.get(2).copied() == Some("@host") {
                        let wid = Uuid::new_v4();
                        self.peer_manager
                            .broadcast(WireMessage::ShellPermissionRequest {
                                requester_id: self.node_id.clone(),
                                requester_name: self.user_name.clone(),
                                widget_id: wid,
                            })
                            .await;
                        self.status_message =
                            String::from("Sent @host shell permission request to room...");
                    } else {
                        let wid = Uuid::new_v4();
                        let name = self.user_name.clone();
                        self.spawn_local_shell(wid, format!("Shell ({name})"), name)
                            .await;
                    }
                }
                _ => {
                    self.status_message =
                        String::from("Usage: :new text [title] | :new shell [@host]");
                }
            },
            "color" => {
                if let Some(spec) = parts.get(1) {
                    match RgbColor::parse(spec) {
                        Ok(c) => {
                            self.brush_color = c;
                            self.status_message = format!("Brush color set to {spec}");
                        }
                        Err(e) => self.status_message = format!("{e}"),
                    }
                } else {
                    self.status_message = String::from("Usage: :color <name|#RRGGBB>");
                }
            }
            "brush" => {
                if let Some(sz) = parts.get(1).and_then(|s| s.parse::<u8>().ok()) {
                    if (1..=3).contains(&sz) {
                        self.brush_size = sz;
                        self.status_message = format!("Brush size: {sz}x{sz}");
                    } else {
                        self.status_message = String::from("Brush size must be 1, 2, or 3");
                    }
                }
            }
            "bg" => match parts.get(1).copied() {
                Some("dark") => {
                    self.bg_theme = BgTheme::Dark;
                    self.status_message = String::from("Background: dark");
                }
                Some("light") => {
                    self.bg_theme = BgTheme::Light;
                    self.status_message = String::from("Background: light");
                }
                _ => self.status_message = String::from("Usage: :bg <dark|light>"),
            },
            "goto" => {
                if let (Some(Ok(wx)), Some(Ok(wy))) = (
                    parts.get(1).map(|s| s.parse::<i64>()),
                    parts.get(2).map(|s| s.parse::<i64>()),
                ) {
                    let (cols, rows) = self.screen_size;
                    self.viewport.offset_x = wx - i64::from(cols / 2);
                    self.viewport.offset_y = ((wy * 2) - i64::from(rows)) & !1;
                    self.status_message = format!("Jumped to ({wx}, {wy})");
                } else {
                    self.status_message = String::from("Usage: :goto <x> <y>");
                }
            }
            "save" => {
                if let Err(e) = self.save_now().await {
                    self.status_message = format!("Save failed: {e}");
                } else {
                    self.status_message = format!("Saved to {}", self.save_path.display());
                }
            }
            "quit" | "q" => match self.save_now().await {
                Ok(()) => self.should_quit = true,
                Err(e) => self.status_message = format!("Save failed, still open: {e}"),
            },
            other => {
                self.status_message = format!("Unknown command :{other}");
            }
        }
    }

    /// Persist current state atomically to disk.
    pub async fn save_now(&mut self) -> Result<(), String> {
        // A final keystroke may still be waiting in the PTY notification queue.
        for id in self.local_ptys.keys().copied().collect::<Vec<_>>() {
            self.sync_pty_screen(id).await;
        }
        let snapshot = self.state.read().await.clone();
        let path = self.save_path.clone();
        let result = tokio::task::spawn_blocking(move || save_atomic(&path, &snapshot))
            .await
            .map_err(|e| e.to_string())
            .and_then(|res| res.map_err(|e| e.to_string()));
        if let Err(err) = result {
            self.mark_dirty();
            self.retry_at = Some(Instant::now() + Duration::from_secs(2));
            return Err(err);
        }
        self.retry_at = None;
        self.dirty = false;
        Ok(())
    }

    /// Format Markdown tables inside the currently selected Text widget (`Ctrl+F`).
    pub async fn format_selected_markdown_tables(&mut self) {
        let Some(wid) = self.selected_widget else {
            return;
        };
        let Some(mut widget) = self.state.read().await.widgets.get(&wid).cloned() else {
            return;
        };
        if let WidgetKind::Text { lines, .. } = &mut widget.kind {
            let formatted = format_markdown_tables(lines);
            if *lines == formatted {
                self.status_message = String::from("No Markdown table changes");
                return;
            }
            *lines = formatted;
            widget.updated_ts = self.clock.tick();
            widget.updated_by.clone_from(&self.node_id);
            let op = self.state.read().await.edit_op(widget);
            self.emit_op(op).await;
            self.status_message = String::from("Formatted Markdown tables");
        }
    }

    /// Handle an incoming [`NetEvent`] from `tcanvas-net`.
    pub async fn handle_net_event(&mut self, event: NetEvent) {
        match event {
            NetEvent::PeerConnected { node_id, user_name } => {
                self.status_message = format!("Peer joined: {user_name}");
                {
                    let state = self.state.read().await;
                    self.offline_shells.retain(|id| {
                        matches!(state.widgets.get(id).map(|w| &w.kind),
                            Some(WidgetKind::Shell {owner_node_id, ..}) if owner_node_id != &node_id)
                    });
                }
                for (&widget_id, (owner, session_id)) in &self.sessions {
                    if owner == &self.node_id {
                        self.peer_manager
                            .send_to(
                                &node_id,
                                WireMessage::ShellSession {
                                    widget_id,
                                    session_id: session_id.clone(),
                                    active: true,
                                },
                            )
                            .await;
                    }
                }
            }
            NetEvent::PeerDisconnected { node_id } => {
                self.remote_cursors.remove(&node_id);
                let offline: Vec<_> = self
                    .sessions
                    .iter()
                    .filter_map(|(&id, (owner, _))| (owner == &node_id).then_some(id))
                    .collect();
                let count = offline.len();
                for id in offline {
                    self.stop_shell(id).await;
                    self.offline_shells.insert(id);
                }
                self.status_message = if count == 0 {
                    format!("Peer left: {node_id}")
                } else {
                    format!("Host offline. {count} shared terminal(s) now read-only.")
                };
            }
            NetEvent::Message { from_node_id, msg } => match msg {
                WireMessage::FullStateSnapshot { state, .. } => {
                    let remote_state = state.into_state();
                    let removed: Vec<_> = {
                        let mut state = self.state.write().await;
                        if state.room_name != remote_state.room_name {
                            return;
                        }
                        self.clock.witness(remote_state.max_lamport_ts());
                        state.merge_state(&remote_state);
                        self.offline_shells
                            .retain(|id| state.widgets.contains_key(id));
                        self.sessions
                            .iter()
                            .filter_map(|(&id, (owner, _))| {
                                let live = matches!(state.widgets.get(&id).map(|w|&w.kind),
                                Some(WidgetKind::Shell{owner_node_id,..}) if owner_node_id==owner);
                                (!live).then_some(id)
                            })
                            .collect()
                    };
                    for id in removed {
                        self.stop_shell(id).await;
                    }
                    self.mark_dirty();
                }
                WireMessage::SyncOp { op, .. } => {
                    let ts = op.max_lamport_ts();
                    self.clock.witness(ts);
                    if let SyncOp::CursorMove {
                        node_id,
                        user_name,
                        x,
                        y,
                        color,
                    } = op
                    {
                        self.remote_cursors.insert(
                            node_id.clone(),
                            RemoteCursor {
                                node_id,
                                user_name,
                                x,
                                y,
                                color,
                            },
                        );
                    } else {
                        let changed = self.state.write().await.apply_op(&op);
                        if changed {
                            if let SyncOp::DeleteWidget { id, .. } = op {
                                self.stop_shell(id).await;
                                if self.selected_widget == Some(id) {
                                    self.selected_widget = None;
                                    self.mode = AppMode::Command;
                                }
                            }
                            self.mark_dirty();
                        }
                    }
                }
                WireMessage::ShellPermissionRequest {
                    requester_id,
                    requester_name,
                    widget_id,
                } => {
                    self.pending_shell_auth = Some(PendingShellRequest {
                        requester_id,
                        requester_name,
                        widget_id,
                    });
                }
                WireMessage::ShellPermissionDecision {
                    allowed,
                    host_name,
                    widget_id,
                    ..
                } => {
                    if allowed {
                        self.selected_widget = Some(widget_id);
                        self.status_message =
                            format!("{host_name} approved shared shell! Select it to type.");
                    } else {
                        self.status_message = format!("{host_name} denied shared shell request.");
                    }
                }
                WireMessage::ShellSession {
                    widget_id,
                    session_id,
                    active,
                } => {
                    let belongs = matches!(self.state.read().await.widgets.get(&widget_id).map(|w|&w.kind),
                        Some(WidgetKind::Shell{owner_node_id,..}) if owner_node_id==&from_node_id);
                    if !belongs {
                        return;
                    }
                    if active {
                        self.offline_shells.remove(&widget_id);
                        if !self.sessions.contains_key(&widget_id)
                            && self.selected_widget == Some(widget_id)
                        {
                            self.status_message = "Terminal online. Press Enter to resume.".into();
                        }
                        self.sessions.insert(widget_id, (from_node_id, session_id));
                    } else if self
                        .sessions
                        .get(&widget_id)
                        .is_some_and(|(_, id)| id == &session_id)
                    {
                        self.stop_shell(widget_id).await;
                    }
                }
                WireMessage::RemoteShellInputV2 {
                    widget_id,
                    session_id,
                    bytes,
                } => {
                    if self
                        .sessions
                        .get(&widget_id)
                        .is_some_and(|(owner, id)| owner == &self.node_id && id == &session_id)
                    {
                        if let Some(pty) = self.local_ptys.get_mut(&widget_id) {
                            if let Err(e) = pty.write_bytes(&bytes) {
                                self.status_message = format!("Shell input failed: {e}");
                            }
                        }
                    }
                }
                WireMessage::Handshake { .. }
                | WireMessage::Heartbeat { .. }
                | WireMessage::RemoteShellInput { .. }
                | WireMessage::RemoteShellRaw { .. }
                | WireMessage::RemoteShellRawV2 { .. }
                | WireMessage::ChatHistory { .. }
                | WireMessage::ViewportPresence { .. }
                | WireMessage::PresenceLeft { .. }
                | WireMessage::WidgetSyncMode { .. }
                | WireMessage::ChatMessage { .. } => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tcanvas_core::RoomDocument;
    use tcanvas_net::hash_token;

    async fn make_app(state: RoomState) -> App {
        let (peers, _) = PeerManager::new("me", "Alice", hash_token(&state.room_name));
        let dir = std::env::temp_dir();
        App::new(
            "me".into(),
            "Alice".into(),
            Arc::new(RwLock::new(state)),
            peers,
            dir.join(format!("{}.tcanvas", Uuid::new_v4())),
            dir,
            mpsc::unbounded_channel().0,
        )
        .await
    }

    #[tokio::test]
    async fn status_brand_yields_to_messages_and_commands() -> std::io::Result<()> {
        let state = RoomState::new("example");
        let mut app = make_app(state.clone()).await;
        let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 2))?;
        let mut status = |app: &App| -> std::io::Result<String> {
            let frame = terminal.draw(|frame| crate::ui::render_ui(frame, app, &state, 0))?;
            Ok((0..120).map(|x| frame.buffer[(x, 1)].symbol()).collect())
        };
        assert!(status(&app)?.ends_with(" T_ TCanvas "));
        app.status_message = "长".repeat(30);
        assert!(!status(&app)?.contains("TCanvas"));
        app.command_input = Some("help".into());
        assert_eq!(status(&app)?.trim_end(), ":help");
        Ok(())
    }

    #[tokio::test]
    async fn command_bar_ignores_key_releases_but_accepts_repeats() {
        use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

        let mut app = make_app(RoomState::new("example")).await;
        for c in ":new text notes".chars() {
            for kind in [KeyEventKind::Press, KeyEventKind::Release] {
                let key = KeyEvent::new_with_kind(KeyCode::Char(c), KeyModifiers::NONE, kind);
                crate::input::handle_event(&mut app, Event::Key(key)).await;
            }
        }
        assert_eq!(app.command_input.as_deref(), Some("new text notes"));
        let repeat =
            KeyEvent::new_with_kind(KeyCode::Backspace, KeyModifiers::NONE, KeyEventKind::Repeat);
        crate::input::handle_event(&mut app, Event::Key(repeat)).await;
        assert_eq!(app.command_input.as_deref(), Some("new text note"));
    }

    #[tokio::test]
    async fn unchanged_markdown_does_not_advance_the_clock() {
        let mut app = make_app(RoomState::new("example")).await;
        app.spawn_text_widget("note".into()).await;
        app.dirty = false;
        let before = app.clock.counter;
        app.format_selected_markdown_tables().await;
        assert_eq!(app.clock.counter, before);
        assert!(!app.dirty);
    }

    #[tokio::test]
    async fn caret_motion_leaves_the_document_revision_unchanged() {
        use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
        let mut app = make_app(RoomState::new("example")).await;
        let id = Uuid::new_v4();
        app.state.write().await.merge_widget(&Widget {
            id,
            x: 0,
            y: 0,
            width: 30,
            height: 10,
            z_index: 1,
            updated_by: "me".into(),
            updated_ts: 1,
            comments: vec![],
            kind: WidgetKind::Text {
                title: "note".into(),
                file_path: None,
                lines: vec!["abc".into(), "中".into()],
                cursor_row: 0,
                cursor_col: 2,
            },
        });
        app.selected_widget = Some(id);
        app.mode = AppMode::Text;
        let key = Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        crate::input::handle_event(&mut app, key).await;
        let state = app.state.read().await;
        assert!(matches!(
            state.widgets[&id].kind,
            WidgetKind::Text {
                cursor_row: 1,
                cursor_col: 1,
                ..
            }
        ));
        assert_eq!(state.widgets[&id].updated_ts, 1);
        assert!(!app.dirty);
    }

    #[tokio::test]
    async fn opening_then_joining_restores_both_clocks() {
        let mut initial = RoomState::new("example");
        initial.apply_delete_widget(Uuid::new_v4(), 100, "old");
        let mut app = make_app(initial.clone()).await;
        assert_eq!(app.clock.tick(), 101);
        initial.apply_delete_widget(Uuid::new_v4(), 500, "new");
        app.handle_net_event(NetEvent::Message {
            from_node_id: "other".into(),
            msg: WireMessage::FullStateSnapshot {
                from_node_id: "other".into(),
                state: RoomDocument::from_state(&initial),
            },
        })
        .await;
        assert_eq!(app.clock.tick(), 501);
    }

    #[tokio::test]
    async fn continuous_output_and_failed_quit_preserve_unsaved_changes(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut app = make_app(RoomState::new("example")).await;
        app.mark_dirty();
        assert!(!app.save_due(app.dirty_since + Duration::from_millis(100)));
        app.dirty_since -= Duration::from_secs(3);
        app.mark_dirty();
        assert!(app.save_due(Instant::now()));
        let path = app.save_path.clone();
        fs::create_dir(&path)?;
        app.execute_command("quit").await;
        assert!(app.dirty && !app.should_quit);
        assert!(app.status_message.contains("Save failed"));
        assert!(!app.save_due(Instant::now()));
        assert!(app.save_due(Instant::now() + Duration::from_secs(3)));
        fs::remove_dir(&path)?;
        app.execute_command("quit").await;
        assert!(!app.dirty && app.should_quit);
        assert_eq!(tcanvas_core::load_state(&path)?.room_name, "example");
        fs::remove_file(&path)?;
        Ok(())
    }

    #[tokio::test]
    async fn shell_snapshot_is_read_only_until_its_owner_has_a_live_session() {
        let mut state = RoomState::new("example");
        let id = Uuid::new_v4();
        state.merge_widget(&Widget {
            id,
            x: 0,
            y: 0,
            width: 30,
            height: 12,
            z_index: 1,
            updated_ts: 1,
            updated_by: "host".into(),
            comments: Vec::new(),
            kind: WidgetKind::Shell {
                title: "terminal".into(),
                owner_name: "Bob".into(),
                owner_node_id: "host".into(),
                screen_lines: vec!["done".into()],
            },
        });
        let mut app = make_app(state).await;
        app.selected_widget = Some(id);
        let session = |owner: &str, active| NetEvent::Message {
            from_node_id: owner.into(),
            msg: WireMessage::ShellSession {
                widget_id: id,
                session_id: "live".into(),
                active,
            },
        };
        assert!(app.sessions.is_empty());
        app.handle_net_event(session("other", true)).await;
        assert!(app.sessions.is_empty());
        app.handle_net_event(session("host", true)).await;
        assert!(app.sessions.contains_key(&id));
        app.mode = AppMode::Shell;
        app.handle_net_event(NetEvent::PeerDisconnected {
            node_id: "host".into(),
        })
        .await;
        assert_eq!(app.mode, AppMode::Command);
        assert!(app.sessions.is_empty());
        assert!(app.state.read().await.widgets.contains_key(&id));
        assert!(app.offline_shells.contains(&id));
        assert!(app.status_message.contains("offline"));
        for (node, offline) in [("other", true), ("host", false)] {
            app.handle_net_event(NetEvent::PeerConnected {
                node_id: node.into(),
                user_name: "Bob".into(),
            })
            .await;
            assert_eq!(app.offline_shells.contains(&id), offline);
            assert!(app.sessions.is_empty());
        }
        app.handle_net_event(session("host", true)).await;
        assert!(!app.offline_shells.contains(&id));
        assert!(app.sessions.contains_key(&id));
        app.handle_net_event(session("host", false)).await;
        assert!(!app.offline_shells.contains(&id));
        assert!(app.sessions.is_empty());
    }
}
