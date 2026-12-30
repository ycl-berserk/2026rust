use crate::model::{
    ImagePin, PixelCell, RgbColor, RoomState, VectorStroke, Widget, WidgetComment, WidgetKind,
    WidgetVersions,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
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
    /// Create or update a smooth HD vector stroke on the canvas.
    UpsertStroke {
        /// Vector stroke payload.
        stroke: VectorStroke,
    },
    /// Soft-delete a vector stroke using a tombstone.
    DeleteStroke {
        /// Target stroke ID.
        id: Uuid,
        /// Lamport timestamp.
        lamport_ts: u64,
        /// Originating node ID.
        node_id: String,
    },
    /// Create or update a floating widget.
    UpsertWidget {
        /// Full widget state.
        widget: Widget,
    },
    /// An edit carries its causal context so simultaneous drafts can be kept separately.
    EditWidget {
        widget: Widget,
        seen: BTreeMap<String, u64>,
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
            Self::UpsertStroke { stroke } => stroke.updated_ts,
            Self::UpsertWidget { widget } | Self::EditWidget { widget, .. } => widget.updated_ts,
            Self::DeleteStroke { lamport_ts, .. }
            | Self::MoveResizeWidget { lamport_ts, .. }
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
    /// Restore the logical clock before issuing any local operations.
    #[must_use]
    pub fn max_lamport_ts(&self) -> u64 {
        self.canvas
            .pixels
            .values()
            .map(|cell| cell.lamport_ts)
            .chain(self.canvas.strokes.values().map(|s| s.updated_ts))
            .chain(self.canvas.deleted_strokes.values().map(|stamp| stamp.0))
            .chain(self.widgets.values().map(|widget| widget.updated_ts))
            .chain(self.deleted_widgets.values().map(|stamp| stamp.0))
            .chain(self.widget_versions.values().flat_map(|v| {
                [v.created.0, v.layout.0, v.screen.0]
                    .into_iter()
                    .chain(v.comments.values().map(|stamp| stamp.0))
                    .chain(v.seen.values().copied())
            }))
            .max()
            .unwrap_or_default()
    }

    /// Capture the prior text history or the version of each unchanged pin.
    #[must_use]
    pub fn edit_op(&self, mut widget: Widget) -> SyncOp {
        if let WidgetKind::Image { pins, .. } = &mut widget.kind {
            let previous = self.widgets.get(&widget.id);
            let count = pins.len();
            for (index, pin) in pins.iter_mut().enumerate() {
                let prior = previous.and_then(|w| {
                    let WidgetKind::Image { pins, .. } = &w.kind else {
                        return None;
                    };
                    // A second click at the same position can still promote a
                    // marker to the active comment anchor.
                    if index + 1 == count && pins.last().is_some_and(|p| p.peer_id != pin.peer_id) {
                        return None;
                    }
                    let old = pins.iter().find(|p| p.peer_id == pin.peer_id)?;
                    // Never trust a version supplied by a browser.
                    pin.version.clone_from(&old.version);
                    (*pin == *old).then(|| pin_version(old, w))
                });
                pin.version =
                    Some(prior.unwrap_or_else(|| (widget.updated_ts, widget.updated_by.clone())));
            }
        }
        if matches!(
            widget.kind,
            WidgetKind::Text { .. } | WidgetKind::Code { .. }
        ) {
            if let Some(previous) = self.widgets.get(&widget.id) {
                let seen = self.widget_versions.get(&widget.id).map_or_else(
                    || WidgetVersions::initial(previous).seen,
                    |v| v.seen.clone(),
                );
                return SyncOp::EditWidget { widget, seen };
            }
        }
        SyncOp::UpsertWidget { widget }
    }

    /// A validated local edit can update the stored body directly. Build
    /// a replication operation with the *previous* causal context only when
    /// a peer needs it. The callback must validate before mutating the body.
    pub fn edit_local_content(
        &mut self,
        id: Uuid,
        timestamp: u64,
        author: &str,
        replicate: bool,
        edit: impl FnOnce(&mut WidgetKind) -> Option<bool>,
    ) -> Option<(bool, Option<SyncOp>)> {
        let widget = self.widgets.get_mut(&id)?;
        if !is_newer_stamp(timestamp, author, widget.updated_ts, &widget.updated_by) {
            return None;
        }
        let versions = self
            .widget_versions
            .entry(id)
            .or_insert_with(|| WidgetVersions::initial(widget));
        if !edit(&mut widget.kind)? {
            return Some((false, None));
        }
        widget.updated_ts = timestamp;
        widget.updated_by = author.to_owned();
        let outgoing = replicate.then(|| match widget.kind {
            WidgetKind::Text { .. } | WidgetKind::Code { .. } => SyncOp::EditWidget {
                widget: widget.clone(),
                seen: versions.seen.clone(),
            },
            _ => SyncOp::UpsertWidget {
                widget: widget.clone(),
            },
        });
        versions.seen.insert(author.to_owned(), timestamp);
        Some((true, outgoing))
    }

    /// Apply a [`SyncOp`] to `self` using LWW conflict resolution.
    ///
    /// Returns `true` if local state changed.
    pub fn apply_op(&mut self, op: &SyncOp) -> bool {
        self.apply_op_with_conflict(op).0
    }

    /// Report the additional detached draft created by a concurrent edit so
    /// subscribers can receive just the two affected widgets.
    pub fn apply_op_with_conflict(&mut self, op: &SyncOp) -> (bool, Option<Uuid>) {
        let mut copy = None;
        let changed = self.apply_op_inner(op, &mut copy);
        (changed, copy)
    }

    fn apply_op_inner(&mut self, op: &SyncOp, copy: &mut Option<Uuid>) -> bool {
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
            SyncOp::UpsertStroke { stroke } => self.merge_stroke(stroke),
            SyncOp::DeleteStroke {
                id,
                lamport_ts,
                node_id,
            } => self.apply_delete_stroke(*id, *lamport_ts, node_id),
            SyncOp::UpsertWidget { widget } => self.merge_widget(widget),
            SyncOp::EditWidget { widget, seen } => {
                self.merge_versioned(widget, Some(seen), None, copy)
            }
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
                if let Some(w) = self.widgets.get_mut(id) {
                    let v = self
                        .widget_versions
                        .entry(*id)
                        .or_insert_with(|| WidgetVersions::initial(w));
                    if is_newer_stamp(*lamport_ts, node_id, v.layout.0, &v.layout.1) {
                        w.x = *x;
                        w.y = *y;
                        w.width = (*width).max(16);
                        w.height = (*height).max(5);
                        w.z_index = *z_index;
                        v.layout = (*lamport_ts, node_id.clone());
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
                if let Some(w) = self.widgets.get_mut(widget_id) {
                    let v = self
                        .widget_versions
                        .entry(*widget_id)
                        .or_insert_with(|| WidgetVersions::initial(w));
                    if let WidgetKind::Shell {
                        owner_node_id,
                        screen_lines: lines,
                        ..
                    } = &mut w.kind
                    {
                        if owner_node_id == node_id
                            && is_newer_stamp(*lamport_ts, node_id, v.screen.0, &v.screen.1)
                        {
                            lines.clone_from(screen_lines);
                            v.screen = (*lamport_ts, node_id.clone());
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
                if let Some(w) = self.widgets.get_mut(widget_id) {
                    if !w.comments.iter().any(|c| c.id == comment.id) {
                        let v = self
                            .widget_versions
                            .entry(*widget_id)
                            .or_insert_with(|| WidgetVersions::initial(w));
                        v.comments
                            .insert(comment.id, (*lamport_ts, node_id.clone()));
                        w.comments.push(comment.clone());
                        w.comments.sort_by_key(|c| (c.created_at_ms, c.id));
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
                if let Some(w) = self.widgets.get_mut(widget_id) {
                    let v = self
                        .widget_versions
                        .entry(*widget_id)
                        .or_insert_with(|| WidgetVersions::initial(w));
                    if let Some(c) = w.comments.iter_mut().find(|c| c.id == *comment_id) {
                        let stamp = (*lamport_ts, node_id.clone());
                        if v.comments.get(comment_id).is_none_or(|old| *old < stamp) {
                            v.comments.insert(*comment_id, stamp);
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

    /// Create a window or update its content, leaving geometry and PTY output alone.
    pub fn merge_widget(&mut self, incoming: &Widget) -> bool {
        self.merge_versioned(incoming, None, None, &mut None)
    }

    fn merge_versioned(
        &mut self,
        incoming: &Widget,
        seen: Option<&BTreeMap<String, u64>>,
        snapshot: Option<&WidgetVersions>,
        created_copy: &mut Option<Uuid>,
    ) -> bool {
        let id = incoming.id;
        if self.deleted_widgets.contains_key(&id) {
            return false;
        }
        let Some(local) = self.widgets.get_mut(&id) else {
            let mut versions = snapshot
                .cloned()
                .unwrap_or_else(|| WidgetVersions::initial(incoming));
            if let Some(context) = seen {
                merge_context(&mut versions.seen, context);
            }
            self.widget_versions.insert(id, versions);
            self.widgets.insert(id, incoming.clone());
            return true;
        };
        let versions = self
            .widget_versions
            .entry(id)
            .or_insert_with(|| WidgetVersions::initial(local));
        let newer = is_newer_stamp(
            incoming.updated_ts,
            &incoming.updated_by,
            local.updated_ts,
            &local.updated_by,
        );
        let mut changed = false;

        let mut conflict = None;
        if let Some(context) = seen {
            let concurrent = versions
                .seen
                .get(&incoming.updated_by)
                .copied()
                .unwrap_or_default()
                < incoming.updated_ts
                && context.get(&local.updated_by).copied().unwrap_or_default() < local.updated_ts
                && incoming.updated_by != local.updated_by;
            if concurrent && different_text(local, incoming) {
                conflict = Some(conflict_copy(if newer { local } else { incoming }));
            }
            if newer || snapshot.is_some() || conflict.is_some() {
                changed |= merge_context(&mut versions.seen, context);
            }
        }
        if newer || conflict.is_some() || matches!(incoming.kind, WidgetKind::Image { .. }) {
            let prior = versions
                .seen
                .entry(incoming.updated_by.clone())
                .or_default();
            if *prior < incoming.updated_ts {
                *prior = incoming.updated_ts;
                changed = true;
            }
        }

        if let Some(other) = snapshot {
            if other.layout > versions.layout {
                local.x = incoming.x;
                local.y = incoming.y;
                local.width = incoming.width;
                local.height = incoming.height;
                local.z_index = incoming.z_index;
                versions.layout.clone_from(&other.layout);
                changed = true;
            }
            if other.screen > versions.screen {
                if let (
                    WidgetKind::Shell {
                        screen_lines: current,
                        ..
                    },
                    WidgetKind::Shell {
                        screen_lines: received,
                        ..
                    },
                ) = (&mut local.kind, &incoming.kind)
                {
                    current.clone_from(received);
                    versions.screen.clone_from(&other.screen);
                    changed = true;
                }
            }
        }
        // Pins are independent registers. A late image update can still
        // contain another participant's newest position.
        let merged_pins = merge_image_pins(local, incoming);
        if newer {
            let mut next = incoming.kind.clone();
            if let (
                WidgetKind::Shell {
                    screen_lines: current,
                    ..
                },
                WidgetKind::Shell {
                    screen_lines: received,
                    ..
                },
            ) = (&mut local.kind, &mut next)
            {
                std::mem::swap(current, received);
            }
            local.kind = next;
            local.updated_ts = incoming.updated_ts;
            local.updated_by.clone_from(&incoming.updated_by);
            changed = true;
        }
        if let (Some(merged), WidgetKind::Image { pins, .. }) = (merged_pins, &mut local.kind) {
            if *pins != merged {
                *pins = merged;
                changed = true;
            }
        }
        for comment in &incoming.comments {
            let stamp = snapshot.and_then(|other| other.comments.get(&comment.id));
            if let Some(existing) = local.comments.iter_mut().find(|c| c.id == comment.id) {
                if stamp <= versions.comments.get(&comment.id) {
                    continue;
                }
                existing.resolved = comment.resolved;
            } else {
                local.comments.push(comment.clone());
            }
            if let Some(stamp) = stamp {
                versions.comments.insert(comment.id, stamp.clone());
            }
            changed = true;
        }
        if changed && !local.comments.is_empty() {
            local.comments.sort_by_key(|c| (c.created_at_ms, c.id));
        }
        if let Some(copy) = conflict {
            if !self.widgets.contains_key(&copy.id) && self.merge_widget(&copy) {
                *created_copy = Some(copy.id);
                changed = true;
            }
        }
        changed
    }

    /// A deleted UUID is never reused. This includes queued edits with a clock
    /// higher than the deletion and full snapshots arriving after reconnect.
    pub fn apply_delete_widget(&mut self, id: Uuid, lamport_ts: u64, node_id: &str) -> bool {
        let stamp = (lamport_ts, node_id.to_owned());
        if self
            .deleted_widgets
            .get(&id)
            .is_some_and(|old| stamp <= *old)
        {
            return false;
        }
        // An old delete that predates the window itself is not valid.
        if let Some(window) = self.widgets.get(&id) {
            if self.widget_versions.get(&id).map_or_else(
                || !is_newer_stamp(lamport_ts, node_id, window.updated_ts, &window.updated_by),
                |v| stamp <= v.created,
            ) {
                return false;
            }
        }
        self.deleted_widgets.insert(id, stamp);
        self.widgets.remove(&id);
        self.widget_versions.remove(&id);
        true
    }

    fn merge_stroke(&mut self, incoming: &VectorStroke) -> bool {
        if let Some((del_ts, del_node)) = self.canvas.deleted_strokes.get(&incoming.id) {
            if !is_newer_stamp(incoming.updated_ts, &incoming.updated_by, *del_ts, del_node) {
                return false;
            }
        }
        if let Some(existing) = self.canvas.strokes.get(&incoming.id) {
            if !is_newer_stamp(
                incoming.updated_ts,
                &incoming.updated_by,
                existing.updated_ts,
                &existing.updated_by,
            ) {
                return false;
            }
        }
        self.canvas.deleted_strokes.remove(&incoming.id);
        self.canvas.strokes.insert(incoming.id, incoming.clone());
        true
    }

    fn apply_delete_stroke(&mut self, id: Uuid, lamport_ts: u64, node_id: &str) -> bool {
        if let Some((del_ts, del_node)) = self.canvas.deleted_strokes.get(&id) {
            if !is_newer_stamp(lamport_ts, node_id, *del_ts, del_node) {
                return false;
            }
        }
        if let Some(existing) = self.canvas.strokes.get(&id) {
            if !is_newer_stamp(
                lamport_ts,
                node_id,
                existing.updated_ts,
                &existing.updated_by,
            ) {
                return false;
            }
        }
        self.canvas
            .deleted_strokes
            .insert(id, (lamport_ts, node_id.to_owned()));
        self.canvas.strokes.remove(&id);
        true
    }

    /// Merge another snapshot using each field's clock. Returns true on change.
    pub fn merge_state(&mut self, other: &Self) -> bool {
        if self.room_name != other.room_name {
            return false;
        }
        let mut changed = false;
        for (&coord, cell) in &other.canvas.pixels {
            changed |= self.merge_pixel(coord.0, coord.1, cell);
        }
        for (&id, (ts, node)) in &other.canvas.deleted_strokes {
            changed |= self.apply_delete_stroke(id, *ts, node);
        }
        for stroke in other.canvas.strokes.values() {
            changed |= self.merge_stroke(stroke);
        }
        for (&id, (ts, node)) in &other.deleted_widgets {
            changed |= self.apply_delete_widget(id, *ts, node);
        }
        for widget in other.widgets.values() {
            let versions = other.widget_versions.get(&widget.id);
            let legacy;
            let snapshot = if let Some(v) = versions {
                v
            } else {
                legacy = WidgetVersions::initial(widget);
                &legacy
            };
            changed |=
                self.merge_versioned(widget, versions.map(|v| &v.seen), Some(snapshot), &mut None);
        }
        changed
    }
}

fn pin_version(pin: &ImagePin, widget: &Widget) -> (u64, String) {
    pin.version
        .clone()
        .unwrap_or_else(|| (widget.updated_ts, widget.updated_by.clone()))
}

fn merge_image_pins(local: &Widget, incoming: &Widget) -> Option<Vec<ImagePin>> {
    let WidgetKind::Image {
        pins: left,
        data_url: a,
        ..
    } = &local.kind
    else {
        return None;
    };
    let WidgetKind::Image {
        pins: right,
        data_url: b,
        ..
    } = &incoming.kind
    else {
        return None;
    };
    if a != b
        || (left == right
            && local.updated_ts == incoming.updated_ts
            && local.updated_by == incoming.updated_by)
    {
        return None;
    }
    let mut by_peer = BTreeMap::new();
    for (widget, pins) in [(local, left), (incoming, right)] {
        for pin in pins {
            let stamp = pin_version(pin, widget);
            let entry = by_peer
                .entry(&pin.peer_id)
                .or_insert_with(|| (stamp.clone(), pin));
            if stamp > entry.0 {
                *entry = (stamp, pin);
            }
        }
    }
    // Keep the newest marker last for comment anchors. BTreeMap iteration
    // breaks equal-version ties by peer ID for pre-versioned images.
    let mut merged: Vec<_> = by_peer
        .into_values()
        .map(|(version, pin)| ImagePin {
            version: Some(version),
            ..pin.clone()
        })
        .collect();
    merged.sort_by(|a, b| a.version.cmp(&b.version));
    Some(merged)
}

fn merge_context(local: &mut BTreeMap<String, u64>, other: &BTreeMap<String, u64>) -> bool {
    let mut changed = false;
    for (node, ts) in other {
        let current = local.entry(node.clone()).or_default();
        if *ts > *current {
            *current = *ts;
            changed = true;
        }
    }
    changed
}

fn different_text(a: &Widget, b: &Widget) -> bool {
    match (&a.kind, &b.kind) {
        (WidgetKind::Text { lines: left, .. }, WidgetKind::Text { lines: right, .. })
        | (WidgetKind::Code { lines: left, .. }, WidgetKind::Code { lines: right, .. }) => {
            left != right
        }
        _ => false,
    }
}

/// All peers derive the same detached draft for a losing concurrent edit.
/// It never inherits a file path, so it cannot overwrite the original.
fn conflict_copy(widget: &Widget) -> Widget {
    let hash = Sha256::new()
        .chain_update(widget.id.as_bytes())
        .chain_update(widget.updated_ts.to_be_bytes())
        .chain_update(widget.updated_by.as_bytes())
        .finalize();
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash[..16]);
    let mut copy = widget.clone();
    copy.id = Uuid::from_bytes(bytes);
    copy.x = copy.x.saturating_add(32);
    copy.y = copy.y.saturating_add(32);
    copy.z_index = copy.z_index.saturating_add(1);
    copy.comments.clear();
    if let WidgetKind::Text {
        title, file_path, ..
    }
    | WidgetKind::Code {
        title, file_path, ..
    } = &mut copy.kind
    {
        *file_path = None;
        *title = format!("Conflict copy · {title}");
    }
    copy
}
