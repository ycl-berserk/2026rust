use super::*;

type Coord = (i64, i64);

pub(super) enum Ink {
    Draw(VectorStroke),
    Erase(Uuid),
    Clear,
}

/// Per-cell coverage of vector ink. Access while holding the room lock so
/// the index always describes the same revision as the CRDT pixels.
#[derive(Default)]
pub(super) struct StrokeIndex(HashMap<Coord, Vec<Uuid>>);

impl StrokeIndex {
    pub(super) fn build(state: &RoomState) -> Self {
        let mut index = Self::default();
        for stroke in state.canvas.strokes.values() {
            index.add(stroke.id, &rasterize_stroke_coords(stroke));
        }
        index
    }

    fn add(&mut self, id: Uuid, coords: &[Coord]) {
        for &coord in coords {
            self.0.entry(coord).or_default().push(id);
        }
    }

    pub(super) fn color(&self, state: &RoomState, coord: Coord) -> Option<RgbColor> {
        self.0
            .get(&coord)?
            .iter()
            .filter_map(|id| state.canvas.strokes.get(id))
            .max_by_key(|s| stroke_order(s))
            .map(|s| s.color)
    }

    fn visible(&self, state: &RoomState, coord: Coord) -> Option<RgbColor> {
        state
            .canvas
            .get_color(coord.0, coord.1)
            .filter(|&c| self.color(state, coord) != Some(c))
    }
}

impl WorkspaceBackend {
    // Keep the vector edit and its TUI projection together. Otherwise a
    // deletion briefly reveals the old raster and sends it back to the Web.
    pub(super) async fn commit_ink(&self, edit: Ink) -> Result<(), BackendError> {
        let mut state = self.state.write().await;
        let ts = self.next_ts()?;
        let delete = |id| SyncOp::DeleteStroke {
            id,
            lamport_ts: ts,
            node_id: self.node_id.clone(),
        };
        let mut events = Vec::new();
        let mut outgoing = Vec::new();
        let mut delta = CanvasDelta::default();
        let pixels = {
            let mut index = self.stroke_index();
            let pixel = |(x, y), color| PixelUpdate {
                x,
                y,
                cell: PixelCell {
                    color,
                    lamport_ts: ts,
                    node_id: self.node_id.clone(),
                },
            };
            let op = match edit {
                Ink::Draw(stroke) => {
                    delta.track_stroke(&state, &index, stroke.id, Some(&stroke));
                    Some(SyncOp::UpsertStroke { stroke })
                }
                Ink::Erase(id) => {
                    delta.track_stroke(&state, &index, id, None);
                    Some(delete(id))
                }
                Ink::Clear => None,
            };
            if let Some(op) = op {
                if !state.apply_op(&op) {
                    return Err(BackendError::Conflict("outdated stroke".into()));
                }
                outgoing.push(op);
                delta.update_coverage(&mut index, &state, &mut events);
                let erase = matches!(outgoing.last(), Some(SyncOp::DeleteStroke { .. }));
                delta
                    .pixels
                    .iter()
                    .filter_map(|(&coord, old)| {
                        // A TUI edit painted over the original raster is independent.
                        if erase && old.is_some() {
                            return None;
                        }
                        Some(pixel(coord, index.color(&state, coord)))
                    })
                    .collect::<Vec<_>>()
            } else {
                // Only independent TUI pixels need a Web erasure. Other
                // pixels disappear together with the corresponding ink.
                let mut pixels = Vec::new();
                for (&coord, cell) in &state.canvas.pixels {
                    if cell.color.is_some() {
                        pixels.push(pixel(coord, None));
                        if let Some(c) = index.visible(&state, coord) {
                            delta.pixels.insert(coord, Some(c));
                        }
                    }
                }
                let ids: Vec<_> = state.canvas.strokes.keys().copied().collect();
                for id in ids {
                    let op = delete(id);
                    if state.apply_op(&op) {
                        outgoing.push(op);
                        events.push(BackendEvent::StrokeDelete { id: id.to_string() });
                    }
                }
                index.0.clear();
                pixels
            }
        };
        if !pixels.is_empty() {
            let op = SyncOp::SetPixelsBatch { pixels };
            if state.apply_op(&op) {
                outgoing.push(op);
            }
        }
        if outgoing.is_empty() {
            return Ok(());
        }
        delta.finish(self, &state, &mut events);
        self.mark_dirty();
        self.send_changes(events);
        for op in outgoing {
            self.peers
                .broadcast(WireMessage::SyncOp {
                    from_node_id: self.node_id.clone(),
                    op,
                })
                .await;
        }
        Ok(())
    }

    pub(super) fn stroke_index(&self) -> std::sync::MutexGuard<'_, StrokeIndex> {
        self.stroke_index
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub(super) fn visible_pixels(&self, state: &RoomState) -> Vec<CanvasPixelPayload> {
        let index = self.stroke_index();
        state
            .canvas
            .pixels
            .keys()
            .filter_map(|&(x, y)| {
                let color = index.visible(state, (x, y))?;
                Some(CanvasPixelPayload {
                    x,
                    y,
                    color: Some(color),
                })
            })
            .collect()
    }
}

struct StrokeChange {
    prior_version: Option<(u64, String)>,
    removed: Vec<Coord>,
    added: Vec<Coord>,
}

fn stroke_order(stroke: &VectorStroke) -> (u64, &str, Uuid) {
    (stroke.updated_ts, &stroke.updated_by, stroke.id)
}

/// Only cells touched by the operation can change visibility. Capture both
/// ends of a replacement because a stroke may have moved out of a cell.
#[derive(Default)]
pub(super) struct CanvasDelta {
    pixels: HashMap<Coord, Option<RgbColor>>,
    strokes: HashMap<Uuid, StrokeChange>,
}

impl CanvasDelta {
    fn track_stroke(
        &mut self,
        state: &RoomState,
        index: &StrokeIndex,
        id: Uuid,
        next: Option<&VectorStroke>,
    ) {
        let prior = state.canvas.strokes.get(&id);
        if let Some(candidate) = next {
            // Rejoining peers commonly send the same (or an older) revision
            // of nearly every stroke. Skip those before touching point data.
            if prior.is_some_and(|old| stroke_order(old) >= stroke_order(candidate))
                || state
                    .canvas
                    .deleted_strokes
                    .get(&id)
                    .is_some_and(|(ts, by)| {
                        (*ts, by.as_str()) >= (candidate.updated_ts, candidate.updated_by.as_str())
                    })
            {
                return;
            }
        }
        let removed = prior.map(rasterize_stroke_coords).unwrap_or_default();
        let added = next.map(rasterize_stroke_coords).unwrap_or_default();
        for &coord in removed.iter().chain(&added) {
            self.pixels
                .entry(coord)
                .or_insert_with(|| index.visible(state, coord));
        }
        self.strokes.insert(
            id,
            StrokeChange {
                prior_version: prior.map(|s| (s.updated_ts, s.updated_by.clone())),
                removed,
                added,
            },
        );
    }

    pub(super) fn before_op(backend: &WorkspaceBackend, state: &RoomState, op: &SyncOp) -> Self {
        let mut delta = Self::default();
        match op {
            SyncOp::SetPixelsBatch { pixels } => {
                let index = backend.stroke_index();
                for p in pixels {
                    let coord = (p.x, p.y);
                    delta.pixels.insert(coord, index.visible(state, coord));
                }
            }
            SyncOp::UpsertStroke { stroke } => {
                delta.track_stroke(state, &backend.stroke_index(), stroke.id, Some(stroke))
            }
            SyncOp::DeleteStroke { id, .. } => {
                delta.track_stroke(state, &backend.stroke_index(), *id, None)
            }
            _ => {}
        }
        delta
    }

    pub(super) fn before_merge(
        backend: &WorkspaceBackend,
        state: &RoomState,
        incoming: &RoomState,
    ) -> Self {
        Self::capture_merge(&backend.stroke_index(), state, incoming)
    }

    fn capture_merge(index: &StrokeIndex, state: &RoomState, incoming: &RoomState) -> Self {
        let mut delta = Self::default();
        for (&coord, cell) in &incoming.canvas.pixels {
            if cell.color != state.canvas.get_color(coord.0, coord.1) {
                delta.pixels.insert(coord, index.visible(state, coord));
            }
        }
        for (&id, stroke) in &incoming.canvas.strokes {
            delta.track_stroke(state, index, id, Some(stroke));
        }
        for (&id, (ts, by)) in &incoming.canvas.deleted_strokes {
            if !delta.strokes.contains_key(&id)
                && state
                    .canvas
                    .strokes
                    .get(&id)
                    .is_some_and(|old| (*ts, by.as_str(), id) > stroke_order(old))
            {
                delta.track_stroke(state, index, id, None);
            }
        }
        delta
    }

    pub(super) fn finish(
        self,
        backend: &WorkspaceBackend,
        state: &RoomState,
        events: &mut Vec<BackendEvent>,
    ) {
        if self.pixels.is_empty() && self.strokes.is_empty() {
            return;
        }
        self.finish_index(&mut backend.stroke_index(), state, events);
    }

    fn update_coverage(
        &mut self,
        index: &mut StrokeIndex,
        state: &RoomState,
        events: &mut Vec<BackendEvent>,
    ) {
        let first = events.len();
        for (id, change) in self.strokes.drain() {
            let current = state.canvas.strokes.get(&id);
            if change.prior_version.as_ref().map(|(ts, by)| (*ts, by))
                == current.map(|s| (s.updated_ts, &s.updated_by))
            {
                continue;
            }
            for coord in change.removed {
                if let Some(ids) = index.0.get_mut(&coord) {
                    ids.retain(|&key| key != id);
                    if ids.is_empty() {
                        index.0.remove(&coord);
                    }
                }
            }
            if let Some(stroke) = current {
                index.add(id, &change.added);
                events.push(BackendEvent::StrokeUpsert {
                    stroke: stroke.clone(),
                });
            } else {
                events.push(BackendEvent::StrokeDelete { id: id.to_string() });
            }
        }
        // Use the same stacking order as a fresh snapshot, including ties.
        fn order(event: &BackendEvent) -> Option<(u64, &str, Uuid)> {
            match event {
                BackendEvent::StrokeUpsert { stroke } => Some(stroke_order(stroke)),
                _ => None,
            }
        }
        events[first..].sort_unstable_by(|a, b| order(a).cmp(&order(b)));
    }

    fn finish_index(
        mut self,
        index: &mut StrokeIndex,
        state: &RoomState,
        events: &mut Vec<BackendEvent>,
    ) {
        self.update_coverage(index, state, events);
        let pixels: Vec<_> = self
            .pixels
            .into_iter()
            .filter_map(|(coord, old)| {
                let color = index.visible(state, coord);
                (color != old).then_some(CanvasPixelPayload {
                    x: coord.0,
                    y: coord.1,
                    color,
                })
            })
            .collect();
        if !pixels.is_empty() {
            events.push(BackendEvent::PixelsUpdated { pixels });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(id: u128, x: i64, ts: u64, color: RgbColor) -> VectorStroke {
        VectorStroke {
            id: Uuid::from_u128(id),
            color,
            width10: 10,
            points: vec![StrokePoint {
                x10: x * 40,
                y10: 0,
            }],
            updated_ts: ts,
            updated_by: "host".into(),
        }
    }

    fn merge(
        state: &mut RoomState,
        index: &mut StrokeIndex,
        incoming: &RoomState,
    ) -> Vec<BackendEvent> {
        let delta = CanvasDelta::capture_merge(index, state, incoming);
        let mut events = Vec::new();
        if state.merge_state(incoming) {
            delta.finish_index(index, state, &mut events);
        }
        events
    }

    #[test]
    fn overlap_uses_snapshot_order_and_removing_a_cover_reveals_only_changed_pixels() {
        let mut state = RoomState::new("room");
        let red = RgbColor::preset(2);
        let blue = RgbColor::preset(4);
        let cell = PixelCell {
            color: Some(blue),
            lamport_ts: 1,
            node_id: "tui".into(),
        };
        state.canvas.pixels.insert((0, 0), cell.clone());
        state.canvas.pixels.insert((99, 0), cell);
        let mut index = StrokeIndex::build(&state);
        let mut incoming = RoomState::new("room");
        let bottom = dot(1, 0, 2, red);
        let top = dot(2, 0, 2, blue);
        incoming.canvas.strokes.insert(top.id, top.clone());
        incoming.canvas.strokes.insert(bottom.id, bottom.clone());
        let events = merge(&mut state, &mut index, &incoming);
        assert!(matches!(events.as_slice(), [
            BackendEvent::StrokeUpsert { stroke: a },
            BackendEvent::StrokeUpsert { stroke: b },
            BackendEvent::PixelsUpdated { pixels },
        ] if a == &bottom && b == &top && pixels == &[CanvasPixelPayload {x:0, y:0, color:None}]));
        assert_eq!(index.color(&state, (0, 0)), Some(blue));
        assert_eq!(index.visible(&state, (0, 0)), None);
        assert_eq!(index.visible(&state, (99, 0)), Some(blue));

        // A new pixel stamp matching the vector projection should not echo ink.
        let mut echo = RoomState::new("room");
        echo.canvas.pixels.insert(
            (0, 0),
            PixelCell {
                color: Some(blue),
                lamport_ts: 3,
                node_id: "host".into(),
            },
        );
        assert!(merge(&mut state, &mut index, &echo).is_empty());
        let mut removal = RoomState::new("room");
        removal
            .canvas
            .deleted_strokes
            .insert(top.id, (4, "host".into()));
        let events = merge(&mut state, &mut index, &removal);
        assert!(matches!(events.as_slice(), [
            BackendEvent::StrokeDelete {id}, BackendEvent::PixelsUpdated {pixels}
        ] if id == &top.id.to_string() && pixels == &[CanvasPixelPayload {x:0, y:0, color:Some(blue)}]));
        assert_eq!(index.color(&state, (0, 0)), Some(red));
        assert_eq!(index.visible(&state, (0, 0)), Some(blue));
    }

    #[test]
    fn moved_stroke_updates_both_footprints_and_stale_snapshots_never_restore_them() {
        let red = RgbColor::preset(2);
        let mut state = RoomState::new("room");
        let old = dot(1, -1, 1, red);
        state.canvas.strokes.insert(old.id, old.clone());
        let original = state.clone();
        let mut index = StrokeIndex::build(&state);
        let moved = dot(1, 4, 3, red);
        let mut delta = CanvasDelta::default();
        delta.track_stroke(&state, &index, moved.id, Some(&moved));
        assert_eq!(delta.strokes[&moved.id].added, vec![(4, 0)]);
        assert!(state.apply_op(&SyncOp::UpsertStroke {
            stroke: moved.clone()
        }));
        let mut events = Vec::new();
        delta.finish_index(&mut index, &state, &mut events);
        assert_eq!(index.0, StrokeIndex::build(&state).0);
        assert!(!index.0.contains_key(&(-1, 0)));
        assert_eq!(index.color(&state, (4, 0)), Some(red));

        let mut stale = original.clone();
        stale
            .canvas
            .deleted_strokes
            .insert(old.id, (2, "host".into()));
        assert!(CanvasDelta::capture_merge(&index, &state, &stale)
            .strokes
            .is_empty());
        assert!(merge(&mut state, &mut index, &stale).is_empty());
        assert_eq!(index.color(&state, (4, 0)), Some(red));

        let mut deletion = RoomState::new("room");
        deletion
            .canvas
            .deleted_strokes
            .insert(old.id, (5, "host".into()));
        assert_eq!(merge(&mut state, &mut index, &deletion).len(), 1);
        assert!(merge(&mut state, &mut index, &original).is_empty());
        assert!(index.0.is_empty());
    }
}
