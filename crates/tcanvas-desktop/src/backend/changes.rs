use super::*;

impl WorkspaceBackend {
    pub async fn apply_and_broadcast(&self, op: SyncOp) -> Result<(), BackendError> {
        self.commit(op, true, None).await.map(|_| ())
    }

    // Check the editor's base, apply and notify local subscribers under the same
    // write lock. Neither the optimistic request nor a rejected op is an event.
    pub(super) async fn commit(
        &self,
        mut op: SyncOp,
        local: bool,
        base: Option<&str>,
    ) -> Result<Option<Widget>, BackendError> {
        let mut state = self.state.write().await;
        self.clock
            .lock()
            .map_err(|_| BackendError::Lock)?
            .witness(op.max_lamport_ts());
        if local {
            if let SyncOp::UpsertWidget { mut widget } = op {
                let current = state.widgets.get(&widget.id);
                if let Some(expected) = base {
                    let lines = match current.map(|w| &w.kind) {
                        Some(WidgetKind::Text { lines, .. } | WidgetKind::Code { lines, .. }) => {
                            lines
                        }
                        _ => return Err(BackendError::Conflict("document has been closed".into())),
                    };
                    let identical = match &widget.kind {
                        WidgetKind::Text { lines: next, .. }
                        | WidgetKind::Code { lines: next, .. } => next == lines,
                        _ => false,
                    };
                    if !identical && expected != lines.join("\n") {
                        return Err(BackendError::Conflict(
                            "document changed on another client".into(),
                        ));
                    }
                }
                if let Some(old) = current {
                    if std::mem::discriminant(&old.kind) != std::mem::discriminant(&widget.kind) {
                        return Err(BackendError::Conflict("widget type cannot change".into()));
                    }
                    widget.comments.clone_from(&old.comments);
                    (
                        widget.x,
                        widget.y,
                        widget.width,
                        widget.height,
                        widget.z_index,
                    ) = (old.x, old.y, old.width, old.height, old.z_index);
                }
                op = state.edit_op(widget);
            }
        }
        let reply = match &op {
            SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. } if local => {
                Some(widget.id)
            }
            _ => None,
        };
        let incremental = patch::incremental_event(&state, &op);
        self.commit_locked(&mut state, op, local, incremental)
            .await?;
        Ok(reply.and_then(|id| state.widgets.get(&id).cloned()))
    }

    pub(super) async fn commit_locked(
        &self,
        state: &mut RoomState,
        op: SyncOp,
        local: bool,
        incremental: Option<BackendEvent>,
    ) -> Result<(), BackendError> {
        let drawing = canvas::CanvasDelta::before_op(self, state, &op);
        let baseline = match &op {
            SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. } => state
                .widgets
                .get(&widget.id)
                .map(|old| patch::WidgetBaseline::capture(old, widget)),
            _ => None,
        };
        let mut events = Vec::new();
        let (changed, conflict) = state.apply_op_with_conflict(&op);
        if !changed {
            return Err(BackendError::Conflict(
                "operation outdated or target no longer exists".into(),
            ));
        }
        self.mark_dirty();
        let event = match &op {
            SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. } => {
                let actual = state
                    .widgets
                    .get(&widget.id)
                    .ok_or_else(|| BackendError::Conflict("closed".into()))?;
                if let Some(before) = baseline {
                    before.finish(actual, &mut events);
                    None
                } else {
                    Some(BackendEvent::WidgetUpsert {
                        widget: actual.clone(),
                    })
                }
            }
            SyncOp::MoveResizeWidget { id, .. } => state.widgets.get(id).map(patch::layout),
            SyncOp::DeleteWidget { id, .. } => {
                self.remove_session(*id);
                self.synced_widgets.write().await.remove(id);
                Some(BackendEvent::WidgetDelete { id: id.to_string() })
            }
            SyncOp::ShellOutputUpdate {
                widget_id,
                screen_lines,
                ..
            } => Some(incremental.unwrap_or_else(|| BackendEvent::PtyOutput {
                widget_id: widget_id.to_string(),
                lines: screen_lines.clone(),
            })),
            SyncOp::AddComment {
                widget_id, comment, ..
            } => Some(BackendEvent::CommentAdded {
                widget_id: widget_id.to_string(),
                comment: comment.clone(),
            }),
            SyncOp::ResolveComment {
                widget_id,
                comment_id,
                resolved,
                ..
            } => Some(BackendEvent::CommentResolved {
                widget_id: widget_id.to_string(),
                comment_id: comment_id.to_string(),
                resolved: *resolved,
            }),
            SyncOp::SetPixelsBatch { .. }
            | SyncOp::UpsertStroke { .. }
            | SyncOp::DeleteStroke { .. }
            | SyncOp::CursorMove { .. } => None,
        };
        if let Some(event) = event {
            events.push(event);
        }
        if let Some(copy) = conflict.and_then(|id| state.widgets.get(&id)) {
            events.push(BackendEvent::WidgetUpsert {
                widget: copy.clone(),
            });
        }
        drawing.finish(self, state, &mut events);
        self.send_changes(events);
        if let SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. } = &op {
            if let Some(w) = state.widgets.get(&widget.id) {
                self.publish_shell_status(w);
            }
        }
        if local {
            self.peers
                .broadcast(WireMessage::SyncOp {
                    from_node_id: self.node_id.clone(),
                    op,
                })
                .await;
        }
        Ok(())
    }

    pub(super) async fn merge_snapshot(&self, incoming: RoomState) {
        if incoming.room_name != self.room_token {
            return;
        }
        let mut state = self.state.write().await;
        if let Ok(mut clock) = self.clock.lock() {
            clock.witness(incoming.max_lamport_ts());
        }
        let drawing = canvas::CanvasDelta::before_merge(self, &state, &incoming);
        let old_ids: HashSet<_> = state.widgets.keys().copied().collect();
        // Retain baselines only for rows the incoming snapshot may modify.
        let prior: Vec<_> = incoming
            .widgets
            .values()
            .filter_map(|remote| {
                let local = state.widgets.get(&remote.id)?;
                (local != remote).then(|| patch::WidgetBaseline::capture(local, remote))
            })
            .collect();
        if !state.merge_state(&incoming) {
            return;
        }
        self.mark_dirty();
        let mut events = Vec::new();
        let mut sync = self.synced_widgets.write().await;
        for id in old_ids.iter().filter(|id| !state.widgets.contains_key(id)) {
            self.remove_session(*id);
            sync.remove(id);
            events.push(BackendEvent::WidgetDelete { id: id.to_string() });
        }
        drop(sync);
        for old in prior {
            if let Some(actual) = state.widgets.get(&old.id) {
                old.finish(actual, &mut events);
            }
        }
        // Includes conflict copies synthesized locally, absent from incoming.
        for w in state.widgets.values().filter(|w| !old_ids.contains(&w.id)) {
            events.push(BackendEvent::WidgetUpsert { widget: w.clone() });
        }
        drawing.finish(self, &state, &mut events);
        let shells: Vec<_> = events
            .iter()
            .filter_map(|ev| match ev {
                BackendEvent::WidgetUpsert { widget }
                    if matches!(widget.kind, WidgetKind::Shell { .. }) =>
                {
                    Some(widget.id)
                }
                _ => None,
            })
            .collect();
        self.send_changes(events);
        for id in shells {
            self.publish_shell_status(&state.widgets[&id]);
        }
    }

    pub(super) fn send_changes(&self, mut events: Vec<BackendEvent>) {
        match events.len() {
            0 => {}
            1 => {
                if let Some(event) = events.pop() {
                    let _ = self.events_tx.send(event);
                }
            }
            _ => {
                // One broadcast slot even for thousands of edits. The SSE
                // writer streams ordinary frames for old and new clients.
                let _ = self.events_tx.send(BackendEvent::Batch { events });
            }
        }
    }
}
