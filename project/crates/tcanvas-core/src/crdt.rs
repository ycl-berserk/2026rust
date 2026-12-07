use crate::model::{PixelCell, RgbColor, RoomState, Widget, WidgetComment, WidgetKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Local Lamport logical clock for total causal ordering across peers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LamportClock {
    /// Owning peer node identifier.
    pub node_id: String,
    /// Current logical counter.
    pub counter: u64,
}

impl LamportClock {
    /// Create a new [`LamportClock`] initialized to `0`.
    #[must_use]
    pub fn new(node_id: impl Into<String>) -> Self {
        Self {
            node_id: node_id.into(),
            counter: 0,
        }
    }

    /// Advance the clock for a local operation and return the new timestamp.
    pub fn tick(&mut self) -> u64 {
        self.counter = self.counter.saturating_add(1);
        self.counter
    }

    /// Witness a remote timestamp and advance local counter if behind.
    pub fn witness(&mut self, remote_ts: u64) {
        if remote_ts > self.counter {
            self.counter = remote_ts;
        }
    }
}

/// A single pixel mutation at `(x, y)` with LWW metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelUpdate {
    /// World pixel X coordinate.
    pub x: i64,
    /// World pixel Y coordinate.
    pub y: i64,
    /// New pixel cell payload.
    pub cell: PixelCell,
}

/// Incremental CRDT synchronization operation broadcast between peers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncOp {
    /// Batch of painted or erased canvas pixels.
    SetPixelsBatch {
        /// Pixel updates to merge via LWW.
        pixels: Vec<PixelUpdate>,
    },
    /// Create or update a floating widget.
    UpsertWidget {
        /// Full widget state.
        widget: Widget,
    },
    /// Move or resize an existing floating widget.
    MoveResizeWidget {
        /// Target widget ID.
        id: Uuid,
        /// New world X.
        x: i64,
        /// New world Y.
        y: i64,
        /// New width in columns.
        width: u16,
        /// New height in rows.
        height: u16,
        /// New stacking order.
        z_index: u32,
        /// Lamport timestamp.
        lamport_ts: u64,
        /// Originating node ID.
        node_id: String,
    },
    /// Soft-delete a widget using a tombstone.
    DeleteWidget {
        /// Target widget ID.
        id: Uuid,
        /// Lamport timestamp.
        lamport_ts: u64,
        /// Originating node ID.
        node_id: String,
    },
    /// Update the live screen buffer of a shared PTY shell widget.
    ShellOutputUpdate {
        /// Target shell widget ID.
        widget_id: Uuid,
        /// Latest terminal screen lines.
        screen_lines: Vec<String>,
        /// Lamport timestamp.
        lamport_ts: u64,
        /// Originating node ID.
        node_id: String,
    },
    /// Attach a non-destructive comment to any widget (additive set merge, never modifies content).
    AddComment {
        /// Target widget ID.
        widget_id: Uuid,
        /// Comment payload.
        comment: WidgetComment,
        /// Lamport timestamp.
        lamport_ts: u64,
        /// Originating node ID.
        node_id: String,
    },
    /// Mark a widget comment as resolved or reopened.
    ResolveComment {
        /// Target widget ID.
        widget_id: Uuid,
        /// Target comment ID.
        comment_id: Uuid,
        /// New resolved state.
        resolved: bool,
        /// Lamport timestamp.
        lamport_ts: u64,
        /// Originating node ID.
        node_id: String,
    },
    /// Ephemeral collaborator cursor broadcast.
    CursorMove {
        /// Collaborator node ID.
        node_id: String,
        /// Collaborator display name.
        user_name: String,
        /// World X coordinate.
        x: i64,
        /// World Y coordinate.
        y: i64,
        /// Collaborator badge color.
        color: RgbColor,
    },
}

impl SyncOp {
    /// Return the highest Lamport timestamp carried by this operation, if any.
    #[must_use]
    pub fn max_lamport_ts(&self) -> u64 {
        match self {
            Self::SetPixelsBatch { pixels } => {
                pixels.iter().map(|p| p.cell.lamport_ts).max().unwrap_or(0)
            }
            Self::UpsertWidget { widget } => widget.updated_ts,
            Self::MoveResizeWidget { lamport_ts, .. }
            | Self::DeleteWidget { lamport_ts, .. }
            | Self::ShellOutputUpdate { lamport_ts, .. }
            | Self::AddComment { lamport_ts, .. }
            | Self::ResolveComment { lamport_ts, .. } => *lamport_ts,
            Self::CursorMove { .. } => 0,
        }
    }
}

/// Compare two LWW version stamps `(ts, node_id)` using strict total ordering.
#[must_use]
pub fn is_newer_stamp(new_ts: u64, new_node: &str, old_ts: u64, old_node: &str) -> bool {
    (new_ts, new_node) > (old_ts, old_node)
}

impl RoomState {
    /// Apply a [`SyncOp`] to `self` using LWW conflict resolution.
    ///
    /// Returns `true` if local state changed.
    pub fn apply_op(&mut self, op: &SyncOp) -> bool {
        match op {
            SyncOp::SetPixelsBatch { pixels } => {
                let mut changed = false;
                for update in pixels {
                    if self.merge_pixel(update.x, update.y, &update.cell) {
                        changed = true;
                    }
                }
                changed
            }
            SyncOp::UpsertWidget { widget } => self.merge_widget(widget),
            SyncOp::MoveResizeWidget {
                id,
                x,
                y,
                width,
                height,
                z_index,
                lamport_ts,
                node_id,
            } => {
                if self.is_tombstoned(*id, *lamport_ts, node_id) {
                    return false;
                }
                if let Some(w) = self.widgets.get_mut(id) {
                    if is_newer_stamp(*lamport_ts, node_id, w.updated_ts, &w.updated_by) {
                        w.x = *x;
                        w.y = *y;
                        w.width = (*width).max(16);
                        w.height = (*height).max(5);
                        w.z_index = *z_index;
                        w.updated_ts = *lamport_ts;
                        w.updated_by = node_id.clone();
                        return true;
                    }
                }
                false
            }
            SyncOp::DeleteWidget {
                id,
                lamport_ts,
                node_id,
            } => self.apply_delete_widget(*id, *lamport_ts, node_id),
            SyncOp::ShellOutputUpdate {
                widget_id,
                screen_lines,
                lamport_ts,
                node_id,
            } => {
                if self.is_tombstoned(*widget_id, *lamport_ts, node_id) {
                    return false;
                }
                if let Some(w) = self.widgets.get_mut(widget_id) {
                    if is_newer_stamp(*lamport_ts, node_id, w.updated_ts, &w.updated_by) {
                        if let WidgetKind::Shell {
                            screen_lines: ref mut lines,
                            ..
                        } = w.kind
                        {
                            *lines = screen_lines.clone();
                            w.updated_ts = *lamport_ts;
                            w.updated_by = node_id.clone();
                            return true;
                        }
                    }
                }
                false
            }
            SyncOp::AddComment {
                widget_id,
                comment,
                lamport_ts,
                node_id,
            } => {
                if self.is_tombstoned(*widget_id, *lamport_ts, node_id) {
                    return false;
                }
                if let Some(w) = self.widgets.get_mut(widget_id) {
                    if !w.comments.iter().any(|c| c.id == comment.id) {
                        w.comments.push(comment.clone());
                        return true;
                    }
                }
                false
            }
            SyncOp::ResolveComment {
                widget_id,
                comment_id,
                resolved,
                lamport_ts,
                node_id,
            } => {
                if self.is_tombstoned(*widget_id, *lamport_ts, node_id) {
                    return false;
                }
                if let Some(w) = self.widgets.get_mut(widget_id) {
                    if let Some(c) = w.comments.iter_mut().find(|c| c.id == *comment_id) {
                        if c.resolved != *resolved {
                            c.resolved = *resolved;
                            return true;
                        }
                    }
                }
                false
            }
            SyncOp::CursorMove { .. } => false,
        }
    }

    /// Merge a single [`PixelCell`] at `(x, y)` using LWW total ordering.
    pub fn merge_pixel(&mut self, x: i64, y: i64, incoming: &PixelCell) -> bool {
        match self.canvas.pixels.get_mut(&(x, y)) {
            Some(local) => {
                if is_newer_stamp(
                    incoming.lamport_ts,
                    &incoming.node_id,
                    local.lamport_ts,
                    &local.node_id,
                ) {
                    *local = incoming.clone();
                    true
                } else {
                    false
                }
            }
            None => {
                self.canvas.pixels.insert((x, y), incoming.clone());
                true
            }
        }
    }

    /// Merge a [`Widget`] snapshot respecting tombstones, LWW ordering, and additive comment union.
    pub fn merge_widget(&mut self, incoming: &Widget) -> bool {
        if self.is_tombstoned(incoming.id, incoming.updated_ts, &incoming.updated_by) {
            return false;
        }
        match self.widgets.get_mut(&incoming.id) {
            Some(local) => {
                let mut merged_comments = local.comments.clone();
                let mut comments_changed = false;
                for c in &incoming.comments {
                    if let Some(existing) = merged_comments.iter_mut().find(|x| x.id == c.id) {
                        if c.resolved && !existing.resolved {
                            existing.resolved = true;
                            comments_changed = true;
                        }
                    } else {
                        merged_comments.push(c.clone());
                        comments_changed = true;
                    }
                }

                if is_newer_stamp(
                    incoming.updated_ts,
                    &incoming.updated_by,
                    local.updated_ts,
                    &local.updated_by,
                ) {
                    *local = incoming.clone();
                    local.comments = merged_comments;
                    true
                } else if comments_changed {
                    local.comments = merged_comments;
                    true
                } else {
                    false
                }
            }
            None => {
                self.widgets.insert(incoming.id, incoming.clone());
                true
            }
        }
    }

    /// Record a tombstone for `id` and remove the widget if the delete is newer.
    pub fn apply_delete_widget(&mut self, id: Uuid, lamport_ts: u64, node_id: &str) -> bool {
        if let Some((old_ts, old_node)) = self.deleted_widgets.get(&id) {
            if !is_newer_stamp(lamport_ts, node_id, *old_ts, old_node) {
                return false;
            }
        }
        self.deleted_widgets
            .insert(id, (lamport_ts, node_id.to_string()));
        if let Some(existing) = self.widgets.get(&id) {
            if is_newer_stamp(
                lamport_ts,
                node_id,
                existing.updated_ts,
                &existing.updated_by,
            ) {
                self.widgets.remove(&id);
                return true;
            }
            return false;
        }
        true
    }

    /// Merge another full [`RoomState`] snapshot into `self` (used on initial join).
    pub fn merge_state(&mut self, other: &Self) {
        for (&coord, cell) in &other.canvas.pixels {
            self.merge_pixel(coord.0, coord.1, cell);
        }
        for (&id, (ts, node)) in &other.deleted_widgets {
            self.apply_delete_widget(id, *ts, node);
        }
        for widget in other.widgets.values() {
            self.merge_widget(widget);
        }
    }

    fn is_tombstoned(&self, id: Uuid, ts: u64, node_id: &str) -> bool {
        if let Some((del_ts, del_node)) = self.deleted_widgets.get(&id) {
            !is_newer_stamp(ts, node_id, *del_ts, del_node)
        } else {
            false
        }
    }
}
