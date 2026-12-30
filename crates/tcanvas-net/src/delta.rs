//! V3/V4 compression belongs to a single ordered stream, below CRDT merge.
//! Each direction remembers what crossed the wire, even if the application
//! rejected an operation or kept a concurrent draft instead.

use crate::protocol::{decode_message, read_payload, write_message, MAX_MESSAGE_BYTES};
use crate::{NetError, NetResult, WireMessage};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::VecDeque;
use tcanvas_core::{row_patches, RowPatch, SyncOp, TextPatch, Widget, WidgetKind};
use tokio::io::{AsyncRead, AsyncWrite};
use uuid::Uuid;

// Both endpoints evict in wire order, using UTF-8 byte lengths (independent of
// allocator and platform). Larger items continue to travel as ordinary frames.
const CACHE_BYTES: usize = 32 * 1024 * 1024;
const CACHE_ITEMS: usize = 64;
const MAX_ROW_PATCHES: usize = 32;
const MAX_SCREEN_ROWS: usize = u16::MAX as usize;

// Keep the V3 text splice / null representation byte-for-byte compatible.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Delta {
    Text(Option<TextPatch>),
    Rows { rows: Vec<RowPatch> },
}

fn smaller_row_delta(base: &str, op: &SyncOp, patch: &TextPatch) -> NetResult<Option<Delta>> {
    let SyncOp::ShellOutputUpdate { screen_lines, .. } = op else {
        return Ok(None);
    };
    // The common single-row edit needs neither a JSON decode nor a row diff.
    // A multi-row change in the serialized array crosses a row separator.
    if patch.insert.len() < 96
        || !patch.insert.contains("\",\"")
        || screen_lines.len() > MAX_SCREEN_ROWS
    {
        return Ok(None);
    }
    let Ok(old) = serde_json::from_str::<Vec<String>>(base) else {
        return Ok(None);
    };
    if old.len() != screen_lines.len() {
        return Ok(None);
    }
    let rows = row_patches(&old, screen_lines);
    if !(2..=MAX_ROW_PATCHES).contains(&rows.len()) {
        return Ok(None);
    }
    let delta = Delta::Rows { rows };
    // The raw insert alone is a lower bound for the V3 splice and the full
    // screen. Only encode row edits if they beat both, including JSON overhead.
    Ok((json(&delta)?.len() < patch.insert.len()).then_some(delta))
}

#[derive(Default)]
pub(crate) struct DeltaCache {
    recent: VecDeque<(Uuid, String)>,
    bytes: usize,
    allow_rows: bool,
}

impl DeltaCache {
    pub(crate) fn for_peer(protocol: u8) -> Self {
        Self {
            allow_rows: protocol >= 4,
            ..Self::default()
        }
    }

    fn remove(&mut self, id: Uuid) -> Option<String> {
        let index = self.recent.iter().position(|(key, _)| *key == id)?;
        let (_, body) = self.recent.remove(index)?;
        self.bytes -= body.len();
        Some(body)
    }

    fn insert(&mut self, id: Uuid, body: String) -> Option<(String, &str)> {
        let previous = self.remove(id);
        if body.len() > CACHE_BYTES {
            return None;
        }
        self.bytes += body.len();
        self.recent.push_back((id, body));
        while self.bytes > CACHE_BYTES || self.recent.len() > CACHE_ITEMS {
            if let Some((_, evicted)) = self.recent.pop_front() {
                self.bytes -= evicted.len();
            }
        }
        Some((previous?, self.recent.back()?.1.as_str()))
    }

    fn observe(&mut self, msg: &WireMessage) -> NetResult<Option<(String, &str)>> {
        match msg {
            WireMessage::FullStateSnapshot { state, .. } => {
                self.recent.clear();
                self.bytes = 0;
                for widget in &state.widgets {
                    self.insert(widget.id, widget_body(widget)?);
                }
            }
            WireMessage::SyncOp {
                op: SyncOp::DeleteWidget { id, .. },
                ..
            } => {
                self.remove(*id);
            }
            WireMessage::SyncOp {
                op: SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. },
                ..
            } => {
                return Ok(self.insert(widget.id, widget_body(widget)?));
            }
            WireMessage::SyncOp {
                op:
                    SyncOp::ShellOutputUpdate {
                        widget_id,
                        screen_lines,
                        ..
                    },
                ..
            } => {
                return Ok(self.insert(*widget_id, json(screen_lines)?));
            }
            _ => {}
        }
        Ok(None)
    }

    pub(crate) async fn write<W: AsyncWrite + Unpin>(
        &mut self,
        writer: &mut W,
        mut msg: WireMessage,
    ) -> NetResult<()> {
        let allow_rows = self.allow_rows;
        if let (Some((base, body)), WireMessage::SyncOp { from_node_id, op }) =
            (self.observe(&msg)?, &mut msg)
        {
            let patch = TextPatch::between(&base, body);
            // Leave small operations and wholesale rewrites as ordinary messages.
            let inserted = patch.as_ref().map_or(0, |p| p.insert.len());
            let rows = match &patch {
                Some(change) if allow_rows => smaller_row_delta(&base, op, change)?,
                _ => None,
            };
            if rows.is_some() || body.len() > inserted + 48 {
                set_body(op, None)?;
                return write_message(
                    writer,
                    &(from_node_id, op, rows.unwrap_or(Delta::Text(patch))),
                    MAX_MESSAGE_BYTES - body.len(),
                )
                .await;
            }
        }
        write_message(writer, &msg, MAX_MESSAGE_BYTES).await
    }

    pub(crate) async fn read<R: AsyncRead + Unpin>(
        &mut self,
        reader: &mut R,
    ) -> NetResult<Option<WireMessage>> {
        let Some(payload) = read_payload(reader).await? else {
            return Ok(None);
        };
        // Ordinary, externally tagged WireMessages are objects. Only delta
        // tuples begin with '['. A null splice reuses the exact previous body.
        if payload.first() != Some(&b'[') {
            let msg = decode_message(&payload)?;
            self.observe(&msg)?;
            return Ok(Some(msg));
        }
        let (from_node_id, mut op, patch): (String, SyncOp, Delta) =
            serde_json::from_slice(&payload).map_err(codec)?;
        let id = match &op {
            SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. } => widget.id,
            SyncOp::ShellOutputUpdate { widget_id, .. } => *widget_id,
            _ => return Err(NetError::Codec("invalid delta operation".into())),
        };
        let base = self
            .remove(id)
            .ok_or_else(|| NetError::Codec("missing delta base".into()))?;
        let (body, decoded) = match patch {
            Delta::Text(Some(change)) => (
                change
                    .apply(&base)
                    .ok_or_else(|| NetError::Codec("invalid delta range".into()))?,
                false,
            ),
            Delta::Text(None) => (base, false),
            Delta::Rows { rows } => {
                let SyncOp::ShellOutputUpdate { screen_lines, .. } = &mut op else {
                    return Err(NetError::Codec("row delta requires terminal output".into()));
                };
                if !self.allow_rows
                    || !screen_lines.is_empty()
                    || !(1..=MAX_ROW_PATCHES).contains(&rows.len())
                {
                    return Err(NetError::Codec("unexpected terminal row delta".into()));
                }
                *screen_lines = serde_json::from_str(&base).map_err(codec)?;
                for RowPatch { from, to, lines } in rows {
                    // Indices refer to the result of the preceding splice.
                    if from > to
                        || to > screen_lines.len()
                        || screen_lines.len() > MAX_SCREEN_ROWS
                        || screen_lines.len() - (to - from) + lines.len() > MAX_SCREEN_ROWS
                    {
                        return Err(NetError::Codec("invalid terminal row range".into()));
                    }
                    screen_lines.splice(from..to, lines);
                }
                (json(screen_lines)?, true)
            }
        };
        if body.len() > CACHE_BYTES || body.len() + payload.len() > MAX_MESSAGE_BYTES {
            return Err(NetError::Codec("delta exceeds size limit".into()));
        }
        if !decoded {
            set_body(&mut op, Some(&body))?;
        }
        self.insert(id, body);
        Ok(Some(WireMessage::SyncOp { from_node_id, op }))
    }
}

fn codec(error: serde_json::Error) -> NetError {
    NetError::Codec(format!("delta body: {error}"))
}

fn json(value: &impl Serialize) -> NetResult<String> {
    serde_json::to_string(value).map_err(codec)
}

// Keep clocks, layout, cursor, pins and other small fields in the SyncOp.
// Encode arrays losslessly, including [] vs [""], embedded newlines and CRLF.
fn widget_body(widget: &Widget) -> NetResult<String> {
    match &widget.kind {
        WidgetKind::Text { lines, .. } | WidgetKind::Code { lines, .. } => {
            json(&(lines, &widget.comments))
        }
        WidgetKind::Shell { screen_lines, .. } => json(screen_lines),
        WidgetKind::Image { data_url, .. } => Ok(data_url.clone()),
    }
}

fn decode<T: DeserializeOwned + Default>(body: Option<&str>) -> NetResult<T> {
    body.map(serde_json::from_str)
        .transpose()
        .map(Option::unwrap_or_default)
        .map_err(codec)
}

// None strips the cached fields before sending, Some restores them on receipt.
fn set_body(op: &mut SyncOp, body: Option<&str>) -> NetResult<()> {
    match op {
        SyncOp::UpsertWidget { widget } | SyncOp::EditWidget { widget, .. } => {
            match &mut widget.kind {
                WidgetKind::Text { lines, .. } | WidgetKind::Code { lines, .. } => {
                    (*lines, widget.comments) = decode(body)?;
                }
                WidgetKind::Shell { screen_lines, .. } => *screen_lines = decode(body)?,
                WidgetKind::Image { data_url, .. } => {
                    *data_url = body.unwrap_or_default().to_owned()
                }
            }
        }
        SyncOp::ShellOutputUpdate { screen_lines, .. } => *screen_lines = decode(body)?,
        _ => return Err(NetError::Codec("invalid delta operation".into())),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcanvas_core::{ImagePin, RoomDocument, RoomState, WidgetComment};

    fn message(op: SyncOp) -> WireMessage {
        WireMessage::SyncOp {
            from_node_id: "host".into(),
            op,
        }
    }

    async fn round_trip(
        tx: &mut DeltaCache,
        rx: &mut DeltaCache,
        msg: WireMessage,
    ) -> NetResult<Vec<u8>> {
        let mut packet = Vec::new();
        tx.write(&mut packet, msg.clone()).await?;
        assert_eq!(rx.read(&mut packet.as_slice()).await?, Some(msg));
        Ok(packet)
    }

    #[tokio::test]
    async fn snapshot_seeds_small_lossless_document_and_image_updates() -> NetResult<()> {
        let mut tx = DeltaCache::default();
        let mut rx = DeltaCache::default();
        let mut room = RoomState::new("changes");
        let lines = vec!["🦀".repeat(2500), "文\r\n\x00".into(), String::new()];
        for kind in [
            WidgetKind::Text {
                title: "text".into(),
                file_path: None,
                lines: lines.clone(),
                cursor_row: 1,
                cursor_col: 0,
            },
            WidgetKind::Code {
                title: "code".into(),
                language: "Rust".into(),
                file_path: None,
                lines,
                pinned_range: None,
            },
            WidgetKind::Image {
                title: "photo".into(),
                filename: "pic.png".into(),
                data_url: "X".repeat(10_000),
                pins: vec![],
            },
        ] {
            room.merge_widget(&Widget {
                id: Uuid::new_v4(),
                x: 1,
                y: 2,
                width: 500,
                height: 400,
                z_index: 3,
                updated_by: "host".into(),
                updated_ts: 10,
                kind,
                comments: vec![WidgetComment {
                    id: Uuid::new_v4(),
                    author_id: "other".into(),
                    author_name: "B".into(),
                    author_color: "red".into(),
                    anchor: None,
                    body: "review".into(),
                    created_at_ms: 50,
                    resolved: false,
                }],
            });
        }
        round_trip(
            &mut tx,
            &mut rx,
            WireMessage::FullStateSnapshot {
                from_node_id: "host".into(),
                state: RoomDocument::from_state(&room),
            },
        )
        .await?;
        for widget in room.widgets.values() {
            let mut next = widget.clone();
            next.updated_ts += 1;
            next.comments[0].resolved = true;
            match &mut next.kind {
                WidgetKind::Text {
                    lines, cursor_col, ..
                } => {
                    lines[1].push('🧪');
                    *cursor_col += 1;
                }
                WidgetKind::Code {
                    lines,
                    pinned_range,
                    ..
                } => {
                    lines.insert(1, "中".into());
                    *pinned_range = Some((2, 3));
                }
                WidgetKind::Image { pins, .. } => pins.push(ImagePin {
                    version: None,
                    id: "pin".into(),
                    peer_id: "host".into(),
                    peer_name: "A".into(),
                    color: "red".into(),
                    nx: 200,
                    ny: 100,
                }),
                _ => unreachable!(),
            }
            let packet = round_trip(&mut tx, &mut rx, message(room.edit_op(next))).await?;
            assert!(packet.len() < 1024);
        }
        Ok(())
    }

    #[tokio::test]
    async fn terminal_reuses_output_until_delete_eviction_or_reconnect() -> NetResult<()> {
        let mut tx = DeltaCache::default();
        let mut rx = DeltaCache::default();
        let id = Uuid::new_v4();
        let screen = |seq: u64, suffix: &str| {
            message(SyncOp::ShellOutputUpdate {
                widget_id: id,
                lamport_ts: seq,
                node_id: "host".into(),
                screen_lines: vec!["terminal".repeat(1000), suffix.into()],
            })
        };
        let first = round_trip(&mut tx, &mut rx, screen(1, "A")).await?;
        assert!(first.len() > 8000);
        let repeat = round_trip(&mut tx, &mut rx, screen(2, "A")).await?;
        let changed = round_trip(&mut tx, &mut rx, screen(3, "B")).await?;
        assert!(repeat.len() < 300 && changed.len() < 300);
        let mut fresh = DeltaCache::default();
        assert!(fresh.read(&mut changed.as_slice()).await.is_err());
        round_trip(
            &mut tx,
            &mut rx,
            message(SyncOp::DeleteWidget {
                id,
                lamport_ts: 4,
                node_id: "host".into(),
            }),
        )
        .await?;
        assert!(round_trip(&mut tx, &mut rx, screen(5, "A")).await?.len() > 8000);
        for _ in 0..CACHE_ITEMS {
            let other = Uuid::new_v4();
            tx.insert(other, String::new());
            rx.insert(other, String::new());
        }
        assert!(round_trip(&mut tx, &mut rx, screen(6, "A")).await?.len() > 8000);
        Ok(())
    }

    #[tokio::test]
    async fn v4_screens_switch_between_row_text_and_full_updates_without_losing_the_base(
    ) -> NetResult<()> {
        let id = Uuid::new_v4();
        let mut tx = DeltaCache::for_peer(4);
        let mut rx = DeltaCache::for_peer(4);
        let mut lines: Vec<_> = (0..40)
            .map(|i| format!("{i:02} {}", "屏幕".repeat(40)))
            .collect();
        let output = |lamport_ts, lines: &[String]| {
            message(SyncOp::ShellOutputUpdate {
                widget_id: id,
                node_id: "host".into(),
                lamport_ts,
                screen_lines: lines.to_vec(),
            })
        };
        let first = round_trip(&mut tx, &mut rx, output(1, &lines)).await?;
        assert!(first.len() > 9000);
        lines.remove(0);
        lines.push("末行🦀\r\n\"quoted\"".into());
        let scroll = round_trip(&mut tx, &mut rx, output(2, &lines)).await?;
        assert!(scroll.len() < 320);
        let packet: serde_json::Value = serde_json::from_slice(&scroll[4..]).map_err(codec)?;
        assert_eq!(packet[2]["rows"][0]["to"], 1);
        assert_eq!(packet[2]["rows"][1]["from"], 39);

        lines[1] = "first".into();
        lines[38] = "last".into();
        let changed = round_trip(&mut tx, &mut rx, output(3, &lines)).await?;
        assert!(changed.len() < 320);
        lines[4].push('X');
        let one = round_trip(&mut tx, &mut rx, output(4, &lines)).await?;
        let packet: serde_json::Value = serde_json::from_slice(&one[4..]).map_err(codec)?;
        assert_eq!(packet[2]["insert"], "X");
        let all_new = vec!["replacement".repeat(20); 40];
        let full = round_trip(&mut tx, &mut rx, output(5, &all_new)).await?;
        assert_eq!(full[4], b'{');
        Ok(())
    }

    #[tokio::test]
    async fn row_deltas_require_negotiation_and_validate_each_intermediate_range() -> NetResult<()>
    {
        let id = Uuid::new_v4();
        let op = SyncOp::ShellOutputUpdate {
            widget_id: id,
            node_id: "host".into(),
            lamport_ts: 3,
            screen_lines: vec![],
        };
        let remove = |from, to| RowPatch {
            from,
            to,
            lines: vec![],
        };
        for (version, rows) in [
            (3, vec![remove(0, 1)]),
            (4, vec![remove(1, 0)]),
            (4, vec![remove(0, 1), remove(1, 2)]),
            (4, vec![remove(0, 0); MAX_ROW_PATCHES + 1]),
        ] {
            let mut rx = DeltaCache::for_peer(version);
            rx.insert(id, json(&["a", "b"])?);
            let mut packet = Vec::new();
            write_message(
                &mut packet,
                &("host", &op, Delta::Rows { rows }),
                MAX_MESSAGE_BYTES,
            )
            .await?;
            assert!(matches!(
                rx.read(&mut packet.as_slice()).await,
                Err(NetError::Codec(_))
            ));
        }
        Ok(())
    }
}
