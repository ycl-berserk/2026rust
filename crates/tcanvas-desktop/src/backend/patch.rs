use super::*;
use tcanvas_core::{is_newer_stamp, ImagePin, TextPatch};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub updated_ts: u64,
    pub updated_by: String,
}

impl From<&Widget> for Revision {
    fn from(w: &Widget) -> Self {
        Self {
            updated_ts: w.updated_ts,
            updated_by: w.updated_by.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum WidgetChange {
    Text {
        patch: TextPatch,
    },
    Code {
        patch: Option<TextPatch>,
        pinned_range: Option<(usize, usize)>,
    },
    Pin {
        pin: ImagePin,
    },
    /// Server-only reconciliation when a delayed marker belongs before the
    /// newest one, or a peer supplied several independent positions at once.
    Pins {
        pins: Vec<ImagePin>,
    },
}

// Pin updates keep the other participants' independent versions, including
// markers from legacy snapshots that still use the original image revision.

fn set_pin(pins: &mut Vec<ImagePin>, pin: ImagePin) {
    pins.retain(|p| p.peer_id != pin.peer_id);
    pins.push(pin);
}

impl WorkspaceBackend {
    /// Resolve a browser edit against exactly the revision it was based on.
    /// No other edit can interleave between validation, reconstruction and commit.
    pub async fn patch_widget(
        &self,
        id: Uuid,
        base: Option<Revision>,
        change: WidgetChange,
    ) -> Result<Revision, BackendError> {
        let mut state = self.state.write().await;
        let current = state
            .widgets
            .get(&id)
            .ok_or_else(|| BackendError::Conflict("widget has been closed".into()))?;
        // An image pin is an absolute position scoped to one participant.
        if !matches!(change, WidgetChange::Pin { .. }) && base != Some(current.into()) {
            return Err(BackendError::Conflict(
                "document changed on another client".into(),
            ));
        }
        let previous = Revision::from(current);
        let replicate = self.peers.peer_count().await != 0;
        let timestamp = self.next_ts()?;
        let mut change = change;
        let result =
            state.edit_local_content(id, timestamp, &self.node_id, replicate, |kind| {
                match (kind, &mut change) {
                    (WidgetKind::Text { lines, .. }, WidgetChange::Text { patch }) => {
                        patch.apply_lines(lines)
                    }
                    (
                        WidgetKind::Code {
                            lines,
                            pinned_range,
                            ..
                        },
                        WidgetChange::Code {
                            patch,
                            pinned_range: range,
                        },
                    ) => {
                        let changed = match patch {
                            Some(edit) => edit.apply_lines(lines)?,
                            None => false,
                        };
                        let moved = pinned_range != range;
                        *pinned_range = *range;
                        Some(changed || moved)
                    }
                    (WidgetKind::Image { pins, .. }, WidgetChange::Pin { pin }) => {
                        if let Some(last) = pins.last() {
                            pin.version.clone_from(&last.version);
                            if pin == last {
                                return Some(false);
                            }
                        }
                        for other in pins.iter_mut().filter(|p| p.version.is_none()) {
                            other.version =
                                Some((previous.updated_ts, previous.updated_by.clone()));
                        }
                        pin.version = Some((timestamp, self.node_id.clone()));
                        set_pin(pins, pin.clone());
                        Some(true)
                    }
                    _ => None,
                }
            });
        let (changed, outgoing) = result.ok_or_else(|| {
            BackendError::Conflict("invalid document range, revision or patch type".into())
        })?;
        if !changed {
            return Ok(previous);
        }
        let revision = Revision {
            updated_ts: timestamp,
            updated_by: self.node_id.clone(),
        };
        self.mark_dirty();
        let _ = self.events_tx.send(BackendEvent::WidgetPatch {
            id,
            base: previous,
            revision: revision.clone(),
            change,
        });
        if let Some(op) = outgoing {
            self.peers
                .broadcast(WireMessage::SyncOp {
                    from_node_id: self.node_id.clone(),
                    op,
                })
                .await;
        }
        Ok(revision)
    }
}

/// Layout and comments use separate events. Changed file metadata still
/// needs a complete widget.
fn widget_event(old: &Widget, next: &Widget) -> Option<BackendEvent> {
    if !is_newer_stamp(
        next.updated_ts,
        &next.updated_by,
        old.updated_ts,
        &old.updated_by,
    ) || old.title() != next.title()
    {
        return None;
    }
    let change = match (&old.kind, &next.kind) {
        (
            WidgetKind::Text {
                lines: a,
                file_path: path,
                ..
            },
            WidgetKind::Text {
                lines: b,
                file_path,
                ..
            },
        ) if path == file_path => WidgetChange::Text {
            patch: TextPatch::between_lines(a, b).unwrap_or_else(|| TextPatch {
                from: 0,
                to: 0,
                insert: String::new(),
            }),
        },
        (
            WidgetKind::Code {
                lines: a,
                file_path: path,
                language: lang,
                ..
            },
            WidgetKind::Code {
                lines: b,
                file_path,
                language,
                pinned_range,
                ..
            },
        ) if path == file_path && lang == language => WidgetChange::Code {
            patch: TextPatch::between_lines(a, b),
            pinned_range: *pinned_range,
        },
        _ => return None,
    };
    Some(BackendEvent::WidgetPatch {
        id: next.id,
        base: old.into(),
        revision: next.into(),
        change,
    })
}

/// A peer may send stale copies of other users' pins. Compare the previous
/// image to the merged state, never to the sender's speculative list.
pub(super) struct ImageBase {
    base: Revision,
    pins: Vec<ImagePin>,
}

impl ImageBase {
    fn between(old: &Widget, widget: &Widget) -> Option<Self> {
        let WidgetKind::Image {
            title,
            filename,
            data_url,
            ..
        } = &widget.kind
        else {
            return None;
        };
        let WidgetKind::Image {
            title: name,
            filename: file,
            data_url: url,
            pins,
        } = &old.kind
        else {
            return None;
        };
        if title != name || filename != file || data_url != url {
            return None;
        }
        Some(Self {
            base: old.into(),
            pins: pins.clone(),
        })
    }

    pub(super) fn event(mut self, actual: &Widget) -> Option<BackendEvent> {
        let WidgetKind::Image { pins, .. } = &actual.kind else {
            return None;
        };
        let single = pins.last().filter(|pin| {
            set_pin(&mut self.pins, (*pin).clone());
            self.pins == *pins
        });
        let change = match single {
            Some(pin) => WidgetChange::Pin { pin: pin.clone() },
            None => WidgetChange::Pins { pins: pins.clone() },
        };
        Some(BackendEvent::WidgetPatch {
            id: actual.id,
            base: self.base,
            revision: actual.into(),
            change,
        })
    }
}

pub(super) fn incremental_event(state: &RoomState, op: &SyncOp) -> Option<BackendEvent> {
    match op {
        SyncOp::ShellOutputUpdate {
            widget_id,
            screen_lines: next,
            ..
        } => {
            let WidgetKind::Shell {
                screen_lines: old, ..
            } = &state.widgets.get(widget_id)?.kind
            else {
                return None;
            };
            screen_patch(*widget_id, old, next)
        }
        _ => None,
    }
}

fn screen_patch(widget_id: Uuid, old: &[String], next: &[String]) -> Option<BackendEvent> {
    let patches = tcanvas_core::row_patches(old, next);
    if let [only] = patches.as_slice() {
        if only.from == 0 && only.to == old.len() {
            return None;
        }
    }
    let mut events: Vec<_> = patches
        .into_iter()
        .map(|p| BackendEvent::PtyPatch {
            widget_id,
            from: p.from,
            to: p.to,
            lines: p.lines,
        })
        .collect();
    if events.len() == 1 {
        events.pop()
    } else {
        Some(BackendEvent::Batch { events })
    }
}

pub(super) fn layout(w: &Widget) -> BackendEvent {
    BackendEvent::WidgetMoveResize {
        id: w.id.to_string(),
        x: w.x,
        y: w.y,
        width: w.width,
        height: w.height,
        z_index: w.z_index,
    }
}

/// Record only fields needed to compare the accepted result. In particular,
/// moving an image or resolving a comment never clones its base64 or text.
pub(super) struct WidgetBaseline {
    pub(super) id: Uuid,
    base: Revision,
    geometry: (i64, i64, u16, u16, u32),
    text: Option<BackendEvent>,
    image: Option<ImageBase>,
    screen: Option<Vec<String>>,
    comments: Option<HashMap<Uuid, bool>>,
}

impl WidgetBaseline {
    pub(super) fn capture(old: &Widget, incoming: &Widget) -> Self {
        let screen = match (&old.kind, &incoming.kind) {
            (
                WidgetKind::Shell {
                    screen_lines: a, ..
                },
                WidgetKind::Shell {
                    screen_lines: b, ..
                },
            ) if a != b => Some(a.clone()),
            _ => None,
        };
        Self {
            id: old.id,
            base: old.into(),
            geometry: (old.x, old.y, old.width, old.height, old.z_index),
            text: widget_event(old, incoming),
            image: ImageBase::between(old, incoming),
            screen,
            comments: (old.comments != incoming.comments)
                .then(|| old.comments.iter().map(|c| (c.id, c.resolved)).collect()),
        }
    }

    pub(super) fn finish(self, next: &Widget, events: &mut Vec<BackendEvent>) {
        let id = next.id;
        let revised =
            self.base.updated_ts != next.updated_ts || self.base.updated_by != next.updated_by;
        let pins_changed = matches!((&self.image, &next.kind),
            (Some(prior), WidgetKind::Image {pins,..}) if prior.pins != *pins);
        if revised || pins_changed {
            if let Some(event) = self.text.or_else(|| self.image?.event(next)) {
                events.push(event);
            } else {
                events.push(BackendEvent::WidgetUpsert {
                    widget: next.clone(),
                });
                return;
            }
        }
        if let (
            Some(a),
            WidgetKind::Shell {
                screen_lines: b, ..
            },
        ) = (self.screen, &next.kind)
        {
            if a != *b {
                match screen_patch(id, &a, b) {
                    Some(BackendEvent::Batch { events: rows }) => events.extend(rows),
                    Some(change) => events.push(change),
                    None => events.push(BackendEvent::PtyOutput {
                        widget_id: id.to_string(),
                        lines: b.clone(),
                    }),
                }
            }
        }
        if self.geometry != (next.x, next.y, next.width, next.height, next.z_index) {
            events.push(layout(next));
        }
        if let Some(prior) = self.comments {
            for c in &next.comments {
                match prior.get(&c.id) {
                    None => events.push(BackendEvent::CommentAdded {
                        widget_id: id.to_string(),
                        comment: c.clone(),
                    }),
                    Some(&resolved) if resolved != c.resolved => {
                        events.push(BackendEvent::CommentResolved {
                            widget_id: id.to_string(),
                            comment_id: c.id.to_string(),
                            resolved: c.resolved,
                        })
                    }
                    _ => {}
                }
            }
        }
    }
}
