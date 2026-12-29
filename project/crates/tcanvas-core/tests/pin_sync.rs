use tcanvas_core::{ImagePin, RoomDocument, RoomState, SyncOp, Widget, WidgetKind};
use uuid::Uuid;

const IMAGE: Uuid = Uuid::from_u128(7);

fn marker(peer: &str, x: i32) -> ImagePin {
    ImagePin {
        id: format!("pin-{peer}"),
        peer_id: peer.into(),
        peer_name: peer.into(),
        color: "#fff".into(),
        nx: x,
        ny: 20,
        version: None,
    }
}

fn room(pins: Vec<ImagePin>) -> RoomState {
    let mut state = RoomState::new("pins");
    state.merge_widget(&Widget {
        id: IMAGE,
        x: 0,
        y: 0,
        width: 320,
        height: 240,
        z_index: 1,
        updated_ts: 1,
        updated_by: "host".into(),
        comments: vec![],
        kind: WidgetKind::Image {
            title: "image".into(),
            filename: "a.jpg".into(),
            data_url: "data".into(),
            pins,
        },
    });
    state
}

fn place(state: &mut RoomState, ts: u64, node: &str, peer: &str, x: i32) -> SyncOp {
    let mut widget = state.widgets[&IMAGE].clone();
    widget.updated_ts = ts;
    widget.updated_by = node.into();
    if let WidgetKind::Image { pins, .. } = &mut widget.kind {
        pins.retain(|p| p.peer_id != peer);
        pins.push(marker(peer, x));
    }
    let op = state.edit_op(widget);
    assert!(state.apply_op(&op));
    op
}

fn positions(state: &RoomState) -> Vec<(&str, i32)> {
    let WidgetKind::Image { pins, .. } = &state.widgets[&IMAGE].kind else {
        return vec![];
    };
    pins.iter()
        .map(|pin| (pin.peer_id.as_str(), pin.nx))
        .collect()
}

#[test]
fn image_pins_are_independent_under_reordering_and_snapshot_merge() -> Result<(), serde_json::Error>
{
    let mut a = room(vec![]);
    let mut b = a.clone();
    let left = place(&mut a, 2, "A", "web:alice", 10);
    let right = place(&mut b, 2, "B", "web:bob", 30);
    let restarted: RoomDocument =
        serde_json::from_slice(&serde_json::to_vec(&RoomDocument::from_state(&a))?)?;
    let mut joined = restarted.into_state();
    assert!(joined.merge_state(&b));
    assert!(a.apply_op(&right));
    assert!(b.apply_op(&left));
    assert_eq!(a, b);
    assert_eq!(a, joined);
    assert_eq!(positions(&a), [("web:alice", 10), ("web:bob", 30)]);
    assert!(!a.apply_op(&left));
    assert!(!a.merge_state(&joined));

    // B's later image still carries A's previous position. Its widget clock
    // is newer than the move on A, but the clock of Alice's pin is older.
    let moved = place(&mut a, 3, "A", "web:alice", 40);
    let later = place(&mut b, 5, "B", "web:bob", 60);
    let restarted: RoomDocument =
        serde_json::from_slice(&serde_json::to_vec(&RoomDocument::from_state(&b))?)?;
    let mut rejoined = restarted.into_state();
    rejoined.merge_state(&a);
    a.apply_op(&later);
    b.apply_op(&moved);
    assert_eq!(a, b);
    assert_eq!(a, rejoined);
    assert_eq!(positions(&a), [("web:alice", 40), ("web:bob", 60)]);
    let again = place(&mut a, 6, "A", "web:alice", 40);
    b.apply_op(&again);
    assert_eq!(a, b);
    assert_eq!(positions(&a), [("web:bob", 60), ("web:alice", 40)]);
    Ok(())
}

#[test]
fn legacy_pins_do_not_inherit_unrelated_edits_after_restart() -> Result<(), serde_json::Error> {
    let legacy =
        serde_json::to_string(&RoomDocument::from_state(&room(vec![marker("alice", 20)])))?;
    assert!(!legacy.contains("\"version\":null"));
    let mut a = serde_json::from_str::<RoomDocument>(&legacy)?.into_state();
    let mut b = a.clone();
    assert!(!a.merge_state(&b));
    place(&mut a, 3, "A", "alice", 40);
    place(&mut b, 4, "B", "bob", 60);
    let first = a.clone();
    a.merge_state(&b);
    b.merge_state(&first);
    assert_eq!(a, b);
    assert_eq!(positions(&a), [("alice", 40), ("bob", 60)]);
    Ok(())
}
