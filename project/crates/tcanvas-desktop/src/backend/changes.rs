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
        let prior_count = state.widgets.len();
        if !state.apply_op(&op) {
            return Err(BackendError::Conflict(
                "operation outdated or target no longer exists".into(),
            ));
        }
        self.mark_dirty();
        let mut result = None;
        let event = match &op {
            SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. } => {
                let actual = state
                    .widgets
                    .get(&widget.id)
                    .cloned()
                    .ok_or_else(|| BackendError::Conflict("closed".into()))?;
                result = Some(actual.clone());
                if matches!(op, SyncOp::EditWidget { .. }) && state.widgets.len() > prior_count {
                    Some(BackendEvent::StateSnapshot {
                        widgets: state.sorted_widgets().into_iter().cloned().collect(),
                    })
                } else {
                    Some(BackendEvent::WidgetUpsert { widget: actual })
                }
            }
            SyncOp::MoveResizeWidget { id, .. } => {
                state
                    .widgets
                    .get(id)
                    .map(|w| BackendEvent::WidgetMoveResize {
                        id: id.to_string(),
                        x: w.x,
                        y: w.y,
                        width: w.width,
                        height: w.height,
                        z_index: w.z_index,
                    })
            }
            SyncOp::DeleteWidget { id, .. } => {
                self.remove_session(*id);
                self.synced_widgets.write().await.remove(id);
                Some(BackendEvent::WidgetDelete { id: id.to_string() })
            }
            SyncOp::ShellOutputUpdate {
                widget_id,
                screen_lines,
                ..
            } => Some(BackendEvent::PtyOutput {
                widget_id: widget_id.to_string(),
                lines: screen_lines.clone(),
            }),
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
            SyncOp::CursorMove { .. } | SyncOp::SetPixelsBatch { .. } => None,
        };
        if let Some(event) = event {
            let _ = self.events_tx.send(event);
        }
        if let Some(w) = &result {
            self.publish_shell_status(w);
        }
        if local {
            self.peers
                .broadcast(WireMessage::SyncOp {
                    from_node_id: self.node_id.clone(),
                    op,
                })
                .await;
        }
        Ok(result)
    }

    pub(super) async fn merge_snapshot(&self, incoming: RoomState) {
        if incoming.room_name != self.room_token {
            return;
        }
        let mut state = self.state.write().await;
        if let Ok(mut clock) = self.clock.lock() {
            clock.witness(incoming.max_lamport_ts());
        }
        let old_ids: Vec<_> = state.widgets.keys().copied().collect();
        state.merge_state(&incoming);
        for id in old_ids {
            if !state.widgets.contains_key(&id) {
                self.remove_session(id);
            }
        }
        self.synced_widgets
            .write()
            .await
            .retain(|id| state.widgets.contains_key(id));
        self.mark_dirty();
        let widgets = state.sorted_widgets().into_iter().cloned().collect();
        let _ = self.events_tx.send(BackendEvent::StateSnapshot { widgets });
        for w in state.widgets.values() {
            self.publish_shell_status(w);
        }
    }
}
