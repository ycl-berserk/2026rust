use std::time::{SystemTime, UNIX_EPOCH};
use tcanvas_core::{
    bresenham_line, classify_text_lines, default_room_file, format_markdown_tables, load_state,
    rasterize_stroke_coords, save_atomic, CoreError, PixelCell, PixelUpdate, RgbColor, RoomState,
    StrokePoint, SyncOp, SyntaxTokenKind, VectorStroke, Widget, WidgetKind,
};
use uuid::Uuid;

#[test]
fn lww_pixels_converge_under_shuffled_arrival_order() {
    let ops = [
        SyncOp::SetPixelsBatch {
            pixels: vec![
                PixelUpdate {
                    x: 10,
                    y: -5,
                    cell: PixelCell {
                        color: Some(RgbColor::new(255, 0, 0)),
                        lamport_ts: 1,
                        node_id: String::from("node-a"),
                    },
                },
                PixelUpdate {
                    x: 11,
                    y: -5,
                    cell: PixelCell {
                        color: Some(RgbColor::new(0, 255, 0)),
                        lamport_ts: 2,
                        node_id: String::from("node-a"),
                    },
                },
            ],
        },
        SyncOp::SetPixelsBatch {
            pixels: vec![PixelUpdate {
                x: 10,
                y: -5,
                cell: PixelCell {
                    color: Some(RgbColor::new(0, 0, 255)),
                    lamport_ts: 1,
                    node_id: String::from("node-b"), // same ts, higher node_id wins!
                },
            }],
        },
        SyncOp::SetPixelsBatch {
            pixels: vec![PixelUpdate {
                x: 11,
                y: -5,
                cell: PixelCell {
                    color: None, // erased at ts=3
                    lamport_ts: 3,
                    node_id: String::from("node-a"),
                },
            }],
        },
    ];

    let mut forward = RoomState::new("r");
    for op in &ops {
        forward.apply_op(op);
    }

    let mut reversed = RoomState::new("r");
    for op in ops.iter().rev() {
        reversed.apply_op(op);
    }

    assert_eq!(forward, reversed);
    assert_eq!(
        forward.canvas.get_color(10, -5),
        Some(RgbColor::new(0, 0, 255))
    );
    assert_eq!(forward.canvas.get_color(11, -5), None);
}

#[test]
fn widget_move_resize_and_tombstone_prevent_resurrection() {
    let wid = Uuid::from_u128(42);
    let create = SyncOp::UpsertWidget {
        widget: Widget {
            id: wid,
            x: 5,
            y: 5,
            width: 30,
            height: 10,
            z_index: 1,
            updated_ts: 1,
            updated_by: String::from("a"),
            kind: WidgetKind::Text {
                title: String::from("Notes"),
                file_path: None,
                lines: vec![String::from("hello")],
                cursor_row: 0,
                cursor_col: 0,
            },
            comments: Vec::new(),
        },
    };
    let move_op = SyncOp::MoveResizeWidget {
        id: wid,
        x: 20,
        y: 12,
        width: 40,
        height: 15,
        z_index: 5,
        lamport_ts: 2,
        node_id: String::from("b"),
    };
    let delete_op = SyncOp::DeleteWidget {
        id: wid,
        lamport_ts: 3,
        node_id: String::from("a"),
    };

    // Out-of-order: delete arrives first, then stale create & move arrive later
    let mut state = RoomState::new("test");
    state.apply_op(&delete_op);
    assert!(!state.apply_op(&create));
    assert!(!state.apply_op(&move_op));
    assert!(state.widgets.is_empty());
}

#[test]
fn markdown_table_auto_formatting_and_code_fences() {
    let input = vec![
        String::from("# Title"),
        String::from("| Name | 职责 | Status |"),
        String::from("|---|---|---|"),
        String::from("| core | CRDT 内核 | OK |"),
        String::from("```rust"),
        String::from("fn main() -> u32 { 42 // answer"),
        String::from("```"),
    ];

    let formatted = format_markdown_tables(&input);
    assert_eq!(formatted[1], "| Name | 职责      | Status |");
    assert_eq!(formatted[2], "| ---- | --------- | ------ |");
    assert_eq!(formatted[3], "| core | CRDT 内核 | OK     |");

    let styled = classify_text_lines(&formatted);
    assert_eq!(styled[0][0].kind, SyntaxTokenKind::Heading);
    assert!(styled[5]
        .iter()
        .any(|s| s.kind == SyntaxTokenKind::Keyword && s.text == "fn"));
    assert!(styled[5]
        .iter()
        .any(|s| s.kind == SyntaxTokenKind::TypeName && s.text == "u32"));
    assert!(styled[5]
        .iter()
        .any(|s| s.kind == SyntaxTokenKind::Comment && s.text == "// answer"));
}

#[test]
fn markdown_formatting_skips_incomplete_tables_and_code_examples() {
    let lines = [
        "|single|",
        "",
        "|foo|bar|",
        "|baz|qux|",
        "",
        "|a|b|",
        "|::--|---|",
        "",
        "|a|b|",
        "|---|---|",
        "|x|",
        "",
        "|a|b|",
        "|---|---|",
        "|`x|y`|z|",
        "",
        "    |a|b|",
        "    |---|---|",
        "",
        "````md",
        "```",
        "|a|b|",
        "|---|---|",
        "````",
        "  ~~~md",
        "|a|b|",
        "|---|---|",
        "  ~~~",
        "|a|b|",
        "|---|---|",
        "```",
        "|a|b|",
        "|---|---|",
    ]
    .map(String::from);
    let formatted = format_markdown_tables(&lines);
    let table = lines.len() - 5;
    assert_eq!(formatted[..table], lines[..table]);
    assert_eq!(formatted[table], "| a   | b   |");
    assert_eq!(formatted[table + 1], "| --- | --- |");
    assert_eq!(formatted[table + 2..], lines[table + 2..]);
}

#[test]
fn markdown_formatting_keeps_escapes_and_alignment_markers() {
    let lines = [
        " |a|b|c|",
        " |:---|:---:|---:|",
        r" |x\|y|中|z|",
        " |---|---|---|",
    ]
    .map(String::from);
    let formatted = format_markdown_tables(&lines);
    assert_eq!(formatted[1], " | :--- | :---: | ---: |");
    assert_eq!(formatted[2], r" | x\|y | 中    | z    |");
    assert_eq!(formatted[3], " | ---  | ---   | ---  |");
    assert_eq!(format_markdown_tables(&formatted), formatted);
}

#[test]
fn atomic_tcanvas_roundtrip_and_invalid_version() -> Result<(), Box<dyn std::error::Error>> {
    let mut state = RoomState::new("demo-room");
    state.apply_op(&SyncOp::SetPixelsBatch {
        pixels: vec![PixelUpdate {
            x: -3,
            y: 7,
            cell: PixelCell {
                color: Some(RgbColor::parse("#4EC9B0")?),
                lamport_ts: 5,
                node_id: String::from("alice"),
            },
        }],
    });
    let wid = Uuid::from_u128(777);
    state.apply_op(&SyncOp::UpsertWidget {
        widget: Widget {
            id: wid,
            x: 2,
            y: 4,
            width: 32,
            height: 12,
            z_index: 2,
            updated_ts: 6,
            updated_by: String::from("alice"),
            kind: WidgetKind::Text {
                title: String::from("Spec"),
                file_path: None,
                lines: vec![String::from("line 1")],
                cursor_row: 0,
                cursor_col: 6,
            },
            comments: Vec::new(),
        },
    });

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let path = std::env::temp_dir().join(format!("tcanvas_v2_{nanos}.tcanvas"));
    save_atomic(&path, &state)?;

    let loaded = load_state(&path)?;
    assert_eq!(loaded, state);
    assert_ne!(
        default_room_file("secret-token-123"),
        default_room_file("secret-token-456")
    );

    let bad_path = std::env::temp_dir().join(format!("tcanvas_v2_bad_{nanos}.tcanvas"));
    std::fs::write(
        &bad_path,
        r#"{"version":"bad/0","room_name":"x","pixels":[],"widgets":[],"deleted_widgets":[]}"#,
    )?;
    let err = load_state(&bad_path);
    assert!(matches!(err, Err(CoreError::InvalidFormat(_))));

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(&bad_path);
    Ok(())
}

#[test]
fn bresenham_line_interpolates_vertical_horizontal_and_diagonal_strokes() {
    assert_eq!(bresenham_line(2, 3, 2, 3), vec![(2, 3)]);
    assert_eq!(
        bresenham_line(0, 0, 0, 3),
        vec![(0, 0), (0, 1), (0, 2), (0, 3)]
    );
    assert_eq!(
        bresenham_line(3, 1, 0, 1),
        vec![(3, 1), (2, 1), (1, 1), (0, 1)]
    );
    let diag = bresenham_line(0, 0, 4, 4);
    assert_eq!(diag, vec![(0, 0), (1, 1), (2, 2), (3, 3), (4, 4)]);
    // Verify 8-connected continuity on steep negative-slope diagonal
    let steep = bresenham_line(5, 10, 2, 2);
    assert_eq!(steep.first(), Some(&(5, 10)));
    assert_eq!(steep.last(), Some(&(2, 2)));
    for pair in steep.windows(2) {
        let dx = (pair[1].0 - pair[0].0).abs();
        let dy = (pair[1].1 - pair[0].1).abs();
        assert!(dx <= 1 && dy <= 1);
    }
}

#[test]
fn vector_strokes_converge_respect_tombstones_and_rasterize_for_tui() {
    let id = Uuid::new_v4();
    let stroke = VectorStroke {
        id,
        color: RgbColor::new(86, 156, 214),
        width10: 40,
        points: vec![
            StrokePoint { x10: 0, y10: 0 },
            StrokePoint { x10: 120, y10: 80 },
        ],
        updated_ts: 10,
        updated_by: String::from("web-a"),
    };

    let coords = rasterize_stroke_coords(&stroke);
    assert!(coords.contains(&(0, 0)));
    assert!(coords.contains(&(3, 2)));
    assert!(coords.len() >= 4);

    let mut a = RoomState::new("demo");
    let mut b = RoomState::new("demo");
    let upsert = SyncOp::UpsertStroke {
        stroke: stroke.clone(),
    };
    let delete = SyncOp::DeleteStroke {
        id,
        lamport_ts: 12,
        node_id: String::from("web-b"),
    };

    // Out-of-order arrival: delete before upsert
    assert!(a.apply_op(&upsert));
    assert!(a.apply_op(&delete));
    assert!(b.apply_op(&delete));
    assert!(!b.apply_op(&upsert));

    assert!(a.canvas.strokes.is_empty());
    assert!(b.canvas.strokes.is_empty());
    assert_eq!(a.canvas.deleted_strokes, b.canvas.deleted_strokes);
}
