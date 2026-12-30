use std::fs;
use tcanvas_core::{
    default_room_file, load_state, open_room, save_atomic, LamportClock, PixelCell, RoomDocument,
    RoomState, SyncOp, Widget, WidgetKind,
};
use uuid::Uuid;

fn text(ts: u64, node: &str, body: &str) -> Widget {
    Widget {
        id: Uuid::from_u128(1),
        x: 1,
        y: 2,
        width: 320,
        height: 300,
        z_index: 1,
        updated_ts: ts,
        updated_by: node.to_owned(),
        comments: vec![],
        kind: WidgetKind::Text {
            title: "notes.md".into(),
            file_path: Some("notes.md".into()),
            lines: vec![body.into()],
            cursor_row: 0,
            cursor_col: 0,
        },
    }
}

fn moved(ts: u64) -> SyncOp {
    SyncOp::MoveResizeWidget {
        id: Uuid::from_u128(1),
        x: 55,
        y: 66,
        width: 400,
        height: 400,
        z_index: 8,
        lamport_ts: ts,
        node_id: "bob".into(),
    }
}

fn room() -> RoomState {
    let mut state = RoomState::new("甲");
    state.merge_widget(&text(100, "origin", "initial"));
    state
}

#[test]
fn restart_and_snapshot_clock_include_layout_pixels_and_tombstones() {
    let mut state = room();
    assert!(state.apply_op(&moved(103)));
    let mut target = RoomState::new("甲");
    target.merge_state(&RoomDocument::from_state(&state).into_state());
    assert_eq!(target.max_lamport_ts(), 103);
    target.merge_pixel(
        4,
        5,
        &PixelCell {
            color: None,
            lamport_ts: 104,
            node_id: "bob".into(),
        },
    );
    assert_eq!(target.max_lamport_ts(), 104);
    target.apply_delete_widget(Uuid::from_u128(2), 105, "bob");
    let mut loaded = RoomDocument::from_state(&target).into_state();
    let mut clock = LamportClock::new("restart");
    clock.witness(loaded.max_lamport_ts());
    assert_eq!(clock.counter, 105);
    let edit = loaded.edit_op(text(clock.tick(), "restart", "after reload"));
    assert!(loaded.apply_op(&edit));
    assert!(loaded.apply_op(&moved(clock.tick())));
    assert!(loaded.apply_delete_widget(Uuid::from_u128(1), clock.tick(), "restart"));
}

#[test]
fn edit_and_move_commute_even_across_rejoin() {
    let mut a = room();
    let mut b = a.clone();
    let edit = a.edit_op(text(101, "alice", "after"));
    let resize = moved(102);
    assert!(a.apply_op(&edit));
    assert!(b.apply_op(&resize));
    let mut c = a.clone();
    let mut d = b.clone();
    c.merge_state(&b);
    d.merge_state(&a);
    assert!(a.apply_op(&resize));
    assert!(b.apply_op(&edit));
    assert_eq!(a, b);
    assert_eq!(c, d);
    assert_eq!(a, d);
    let w = &a.widgets[&Uuid::from_u128(1)];
    assert_eq!(w.x, 55);
    assert_eq!(w.kind, text(101, "alice", "after").kind);
}

#[test]
fn concurrent_edits_keep_both_drafts_but_never_bind_conflicts_to_disk() {
    let mut a = room();
    let mut b = a.clone();
    let left = a.edit_op(text(101, "alice", "a draft"));
    let right = b.edit_op(text(101, "bob", "b draft"));
    a.apply_op(&left);
    b.apply_op(&right);
    let mut from_disk = RoomDocument::from_state(&a).into_state();
    from_disk.merge_state(&b);
    a.apply_op(&right);
    b.apply_op(&left);
    assert_eq!(a, b);
    assert_eq!(a, from_disk);
    assert_eq!(a.widgets.len(), 2);
    assert_eq!(
        a.widgets[&Uuid::from_u128(1)].kind,
        text(101, "bob", "b draft").kind
    );
    assert!(a.widgets.values().any(|w| matches!(&w.kind,
        WidgetKind::Text{title,file_path:None,lines,..}
        if title.starts_with("Conflict copy") && lines==&["a draft"])));
    assert!(!a.apply_op(&left));
    let following = a.edit_op(text(102, "charlie", "agreed"));
    assert!(a.apply_op(&following));
    assert!(b.apply_op(&following));
    assert_eq!(a.widgets.len(), 2);
    assert_eq!(a, b);
}

#[test]
fn deleted_window_cannot_reappear_from_a_late_save_or_snapshot() {
    let mut closed = room();
    let mut late = closed.clone();
    let id = Uuid::from_u128(1);
    assert!(!closed.apply_delete_widget(id, 1, "old"));
    assert!(closed.apply_delete_widget(id, 101, "alice"));
    let edit = late.edit_op(text(102, "bob", "late"));
    late.apply_op(&edit);
    assert!(!closed.apply_op(&edit));
    assert!(!closed.merge_widget(&text(103, "bob", "late")));
    closed.merge_state(&late);
    late.merge_state(&closed);
    assert_eq!(closed, late);
    assert!(closed.widgets.is_empty());
}

#[test]
fn terminal_output_does_not_supersede_layout_or_metadata() {
    let mut state = RoomState::new("shell");
    let mut shell = text(100, "alice", "");
    shell.kind = WidgetKind::Shell {
        title: "terminal".into(),
        owner_node_id: "alice".into(),
        owner_name: "A".into(),
        screen_lines: vec![],
    };
    state.merge_widget(&shell);
    let mut earlier = state.clone();
    let output = SyncOp::ShellOutputUpdate {
        widget_id: shell.id,
        screen_lines: vec!["finished".into()],
        lamport_ts: 104,
        node_id: "alice".into(),
    };
    state.apply_op(&output);
    if let WidgetKind::Shell { owner_name, .. } = &mut shell.kind {
        *owner_name = "Alice".into();
    }
    shell.updated_ts = 101;
    earlier.merge_widget(&shell);
    earlier.apply_op(&moved(102));
    let mut merged = state.clone();
    merged.merge_state(&earlier);
    earlier.merge_state(&state);
    assert!(state.apply_op(&moved(102)));
    assert!(state.merge_widget(&shell));
    assert_eq!(state, merged);
    assert_eq!(state, earlier);
    assert_eq!(state.max_lamport_ts(), 104);
    assert_eq!(state.widgets[&shell.id].x, 55);
    assert!(
        matches!(&state.widgets[&shell.id].kind,WidgetKind::Shell{screen_lines,owner_name,..}
        if screen_lines==&["finished"] && owner_name=="Alice")
    );
}

#[test]
fn legacy_names_migrate_only_for_matching_room_and_preserve_a_backup(
) -> Result<(), Box<dyn std::error::Error>> {
    assert_ne!(
        default_room_file("my-team-room1"),
        default_room_file("my-team-room2")
    );
    assert_ne!(default_room_file("甲"), default_room_file("乙"));
    let dir = std::env::temp_dir().join(format!("tcanvas-storage-{}", Uuid::new_v4()));
    fs::create_dir(&dir)?;
    let legacy = dir.join("room_default.tcanvas");
    let mut doc = RoomDocument::from_state(&room());
    doc.widget_versions.clear();
    fs::write(&legacy, serde_json::to_vec(&doc)?)?;
    assert!(open_room(&dir, "乙", None)?.1.widgets.is_empty());
    let (target, mut state) = open_room(&dir, "甲", None)?;
    assert_eq!(target, dir.join(default_room_file("甲")));
    assert_eq!(state.max_lamport_ts(), 100);
    assert!(open_room(&dir, "乙", Some(target.clone())).is_err());
    state.apply_op(&moved(101));
    save_atomic(&target, &state)?;
    save_atomic(&target, &state)?;
    let backup = target.with_extension("previous.tcanvas");
    assert_eq!(load_state(&backup)?.max_lamport_ts(), 100);
    assert_eq!(load_state(&target)?, state);
    assert_eq!(load_state(&legacy)?.max_lamport_ts(), 100);
    for file in [target, backup, legacy] {
        fs::remove_file(file)?;
    }
    fs::remove_dir(dir)?;
    Ok(())
}
