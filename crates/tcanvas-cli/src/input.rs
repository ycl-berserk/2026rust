use crate::app::{App, AppMode, DragState};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::time::{Duration, Instant};
use tcanvas_core::{RgbColor, SyncOp, WidgetKind};
use tcanvas_net::WireMessage;

/// Handle a single `crossterm` terminal event (keyboard or mouse).
pub async fn handle_event(app: &mut App, event: Event) {
    match event {
        // Windows reports key-up events as well as presses and auto-repeats.
        Event::Key(key) if key.kind == KeyEventKind::Release => {}
        Event::Key(key) => handle_key(app, key).await,
        Event::Mouse(mouse) => handle_mouse(app, mouse).await,
        Event::Resize(cols, rows) => {
            app.screen_size = (cols, rows);
        }
        Event::FocusGained | Event::FocusLost | Event::Paste(_) => {}
    }
}

async fn handle_key(app: &mut App, key: KeyEvent) {
    // Host security gate takes priority when a guest requests `@host` shell
    if let Some(req) = app.pending_shell_auth.clone() {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                app.pending_shell_auth = None;
                let title = format!("Shared@{} ({})", app.user_name, req.requester_name);
                app.spawn_local_shell(req.widget_id, title, app.user_name.clone())
                    .await;
                app.peer_manager
                    .send_to(
                        &req.requester_id,
                        WireMessage::ShellPermissionDecision {
                            widget_id: req.widget_id,
                            allowed: true,
                            host_node_id: app.node_id.clone(),
                            host_name: app.user_name.clone(),
                        },
                    )
                    .await;
                app.status_message = format!("Allowed shared shell for {}", req.requester_name);
                return;
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                app.pending_shell_auth = None;
                app.peer_manager
                    .send_to(
                        &req.requester_id,
                        WireMessage::ShellPermissionDecision {
                            widget_id: req.widget_id,
                            allowed: false,
                            host_node_id: app.node_id.clone(),
                            host_name: app.user_name.clone(),
                        },
                    )
                    .await;
                app.status_message = format!("Denied shared shell for {}", req.requester_name);
                return;
            }
            _ => {}
        }
    }

    // Global host kill-switch for shared shells
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('k') {
        app.kill_all_local_shells().await;
        return;
    }

    // Active `:` command bar input
    if let Some(mut buf) = app.command_input.take() {
        match key.code {
            KeyCode::Esc => {
                app.status_message.clear();
            }
            KeyCode::Enter => {
                app.execute_command(&buf).await;
            }
            KeyCode::Backspace => {
                buf.pop();
                app.command_input = Some(buf);
            }
            KeyCode::Char(c) => {
                buf.push(c);
                app.command_input = Some(buf);
            }
            _ => {
                app.command_input = Some(buf);
            }
        }
        return;
    }

    match app.mode {
        AppMode::Command => handle_command_mode_key(app, key).await,
        AppMode::Canvas => handle_canvas_mode_key(app, key).await,
        AppMode::Text => handle_text_mode_key(app, key).await,
        AppMode::Shell => handle_shell_mode_key(app, key).await,
    }
}

async fn handle_command_mode_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char(':') => {
            app.command_input = Some(String::new());
        }
        KeyCode::Char('c') => {
            app.mode = AppMode::Canvas;
            app.status_message = String::from("Canvas mode");
        }
        KeyCode::Char('w') | KeyCode::Up => {
            app.viewport.offset_y -= 8;
        }
        KeyCode::Char('s') | KeyCode::Down => {
            app.viewport.offset_y += 8;
        }
        KeyCode::Char('a') | KeyCode::Left => {
            app.viewport.offset_x -= 4;
        }
        KeyCode::Char('d') | KeyCode::Right => {
            app.viewport.offset_x += 4;
        }
        KeyCode::Tab => {
            cycle_selected_widget(app).await;
        }
        KeyCode::Enter | KeyCode::Char('i') => {
            enter_selected_widget(app).await;
        }
        KeyCode::Delete | KeyCode::Backspace => {
            if let Some(wid) = app.selected_widget.take() {
                let ts = app.clock.tick();
                app.emit_op(SyncOp::DeleteWidget {
                    id: wid,
                    lamport_ts: ts,
                    node_id: app.node_id.clone(),
                })
                .await;
            }
        }
        _ => {}
    }
}

async fn handle_canvas_mode_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.last_drag_pos = None;
            app.mode = AppMode::Command;
            app.status_message = String::from("Command mode");
        }
        KeyCode::Char('w') | KeyCode::Up => app.viewport.offset_y -= 8,
        KeyCode::Char('s') | KeyCode::Down => app.viewport.offset_y += 8,
        KeyCode::Char('a') | KeyCode::Left => app.viewport.offset_x -= 4,
        KeyCode::Char('d') | KeyCode::Right => app.viewport.offset_x += 4,
        KeyCode::Char(c @ '1'..='8') => {
            let idx = (c as u8) - b'0';
            app.brush_color = RgbColor::preset(idx);
            app.status_message = format!("Preset color #{idx}");
        }
        KeyCode::Char('[') => {
            app.brush_size = app.brush_size.saturating_sub(1).max(1);
            app.status_message = format!("Brush size: {}x{}", app.brush_size, app.brush_size);
        }
        KeyCode::Char(']') => {
            app.brush_size = app.brush_size.saturating_add(1).min(3);
            app.status_message = format!("Brush size: {}x{}", app.brush_size, app.brush_size);
        }
        _ => {}
    }
}

async fn handle_text_mode_key(app: &mut App, key: KeyEvent) {
    if key.code == KeyCode::Esc {
        app.mode = AppMode::Command;
        app.status_message = String::from("Command mode");
        return;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('f') {
        app.format_selected_markdown_tables().await;
        return;
    }
    let Some(wid) = app.selected_widget else {
        return;
    };

    // Match mouse navigation: moving a caret is local and must not advance
    // the shared document revision or invalidate another editor's patch.
    if matches!(
        key.code,
        KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right
    ) {
        let mut state = app.state.write().await;
        if let Some(WidgetKind::Text {
            lines,
            cursor_row,
            cursor_col,
            ..
        }) = state.widgets.get_mut(&wid).map(|w| &mut w.kind)
        {
            match key.code {
                KeyCode::Up => *cursor_row = cursor_row.saturating_sub(1),
                KeyCode::Down => *cursor_row = cursor_row.saturating_add(1),
                KeyCode::Left => *cursor_col = cursor_col.saturating_sub(1),
                KeyCode::Right => *cursor_col = cursor_col.saturating_add(1),
                _ => {}
            }
            *cursor_row = (*cursor_row).min(lines.len().saturating_sub(1));
            *cursor_col =
                (*cursor_col).min(lines.get(*cursor_row).map_or(0, |s| s.chars().count()));
        }
        return;
    }
    let mut updated = None;
    {
        let guard = app.state.read().await;
        if let Some(mut w) = guard.widgets.get(&wid).cloned() {
            if let WidgetKind::Text {
                lines,
                cursor_row,
                cursor_col,
                ..
            } = &mut w.kind
            {
                if lines.is_empty() {
                    lines.push(String::new());
                }
                *cursor_row = (*cursor_row).min(lines.len().saturating_sub(1));
                let row_len = lines[*cursor_row].chars().count();
                *cursor_col = (*cursor_col).min(row_len);

                match key.code {
                    KeyCode::Enter => {
                        let byte_idx = char_to_byte_idx(&lines[*cursor_row], *cursor_col);
                        let tail = lines[*cursor_row].split_off(byte_idx);
                        *cursor_row += 1;
                        *cursor_col = 0;
                        lines.insert(*cursor_row, tail);
                    }
                    KeyCode::Backspace => {
                        if *cursor_col > 0 {
                            let b_end = char_to_byte_idx(&lines[*cursor_row], *cursor_col);
                            let b_start = char_to_byte_idx(&lines[*cursor_row], *cursor_col - 1);
                            lines[*cursor_row].replace_range(b_start..b_end, "");
                            *cursor_col -= 1;
                        } else if *cursor_row > 0 {
                            let cur = lines.remove(*cursor_row);
                            *cursor_row -= 1;
                            *cursor_col = lines[*cursor_row].chars().count();
                            lines[*cursor_row].push_str(&cur);
                        } else {
                            return;
                        }
                    }
                    KeyCode::Char(c) => {
                        let byte_idx = char_to_byte_idx(&lines[*cursor_row], *cursor_col);
                        lines[*cursor_row].insert(byte_idx, c);
                        *cursor_col += 1;
                    }
                    _ => return,
                }
                w.updated_ts = app.clock.tick();
                w.updated_by = app.node_id.clone();
                updated = Some(guard.edit_op(w));
            }
        }
    }

    if let Some(op) = updated {
        app.emit_op(op).await;
    }
}

async fn handle_shell_mode_key(app: &mut App, key: KeyEvent) {
    // Double-Esc within 250ms sends raw \x1b to PTY; single Esc exits to Command mode.
    if key.code == KeyCode::Esc {
        let now = Instant::now();
        if let Some(prev) = app.last_esc_at {
            if now.duration_since(prev) <= Duration::from_millis(250) {
                app.last_esc_at = None;
                send_shell_bytes(app, b"\x1b").await;
                return;
            }
        }
        app.last_esc_at = Some(now);
        app.mode = AppMode::Command;
        app.status_message = String::from("Command mode (double-Esc in Shell sends raw ESC)");
        return;
    }
    app.last_esc_at = None;

    let bytes = encode_pty_key(key);
    if !bytes.is_empty() {
        send_shell_bytes(app, &bytes).await;
    }
}

fn read_only_message(app: &App, id: uuid::Uuid) -> &'static str {
    if app.offline_shells.contains(&id) {
        "Terminal offline. Host disconnected. Last output is read-only."
    } else {
        "Read-only snapshot. Use :new shell to start a separate process."
    }
}

async fn send_shell_bytes(app: &mut App, bytes: &[u8]) {
    let Some(wid) = app.selected_widget else {
        return;
    };
    let Some((target, session_id)) = app.sessions.get(&wid) else {
        app.mode = AppMode::Command;
        app.status_message = read_only_message(app, wid).into();
        return;
    };
    if target == &app.node_id {
        if let Some(pty) = app.local_ptys.get_mut(&wid) {
            if let Err(e) = pty.write_bytes(bytes) {
                app.status_message = format!("Shell input failed: {e}");
            }
        }
    } else if !app
        .peer_manager
        .try_send_to(
            target,
            WireMessage::RemoteShellInputV2 {
                widget_id: wid,
                session_id: session_id.clone(),
                bytes: bytes.to_vec(),
            },
        )
        .await
    {
        app.stop_shell(wid).await;
        app.status_message = "Host offline. Input was not sent.".into();
    }
}

fn encode_pty_key(key: KeyEvent) -> Vec<u8> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        if let KeyCode::Char(c) = key.code {
            let lower = c.to_ascii_lowercase();
            if lower.is_ascii_lowercase() {
                return vec![(lower as u8) - b'a' + 1];
            }
        }
    }
    match key.code {
        KeyCode::Char(c) => {
            let mut buf = [0u8; 4];
            let s = c.encode_utf8(&mut buf);
            s.as_bytes().to_vec()
        }
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Backspace => vec![0x7f],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::Up => b"\x1b[A".to_vec(),
        KeyCode::Down => b"\x1b[B".to_vec(),
        KeyCode::Right => b"\x1b[C".to_vec(),
        KeyCode::Left => b"\x1b[D".to_vec(),
        _ => Vec::new(),
    }
}

async fn handle_mouse(app: &mut App, mouse: MouseEvent) {
    let canvas_rows = app.screen_size.1.saturating_sub(1);
    if mouse.row >= canvas_rows {
        return;
    }
    let world_col = app.viewport.offset_x + i64::from(mouse.column);
    let world_row = app.viewport.offset_y.div_euclid(2) + i64::from(mouse.row);

    if matches!(mouse.kind, MouseEventKind::Moved | MouseEventKind::Drag(_)) {
        app.broadcast_cursor(world_col, world_row).await;
    }

    match app.mode {
        AppMode::Canvas => {
            let sq_pos = (world_col.div_euclid(2), world_row);
            match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    app.paint_stroke(None, sq_pos, false).await;
                    app.last_drag_pos = Some(sq_pos);
                }
                MouseEventKind::Drag(MouseButton::Left) => {
                    let prev = app.last_drag_pos;
                    app.paint_stroke(prev, sq_pos, false).await;
                    app.last_drag_pos = Some(sq_pos);
                }
                MouseEventKind::Down(MouseButton::Right) => {
                    app.paint_stroke(None, sq_pos, true).await;
                    app.last_drag_pos = Some(sq_pos);
                }
                MouseEventKind::Drag(MouseButton::Right) => {
                    let prev = app.last_drag_pos;
                    app.paint_stroke(prev, sq_pos, true).await;
                    app.last_drag_pos = Some(sq_pos);
                }
                MouseEventKind::Up(_) => {
                    app.last_drag_pos = None;
                }
                _ => {}
            }
        }
        AppMode::Command => match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let hit = {
                    let guard = app.state.read().await;
                    guard
                        .sorted_widgets()
                        .into_iter()
                        .rev()
                        .find(|w| {
                            world_col >= w.x
                                && world_col < w.x + i64::from(w.width)
                                && world_row >= w.y
                                && world_row < w.y + i64::from(w.height)
                        })
                        .cloned()
                };
                if let Some(w) = hit {
                    app.selected_widget = Some(w.id);
                    let max_z = app.state.read().await.max_z_index().saturating_add(1);
                    let ts = app.clock.tick();
                    app.emit_op(SyncOp::MoveResizeWidget {
                        id: w.id,
                        x: w.x,
                        y: w.y,
                        width: w.width,
                        height: w.height,
                        z_index: max_z,
                        lamport_ts: ts,
                        node_id: app.node_id.clone(),
                    })
                    .await;

                    let on_corner = world_col == w.x + i64::from(w.width) - 1
                        && world_row == w.y + i64::from(w.height) - 1;
                    let on_title = world_row == w.y;
                    if on_corner {
                        app.drag = Some(DragState::Resize {
                            widget_id: w.id,
                            start_mouse_x: mouse.column,
                            start_mouse_y: mouse.row,
                            orig_w: w.width,
                            orig_h: w.height,
                        });
                    } else if on_title {
                        app.drag = Some(DragState::Move {
                            widget_id: w.id,
                            start_mouse_x: mouse.column,
                            start_mouse_y: mouse.row,
                            orig_x: w.x,
                            orig_y: w.y,
                        });
                    }
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some(drag) = app.drag {
                    match drag {
                        DragState::Move {
                            widget_id,
                            start_mouse_x,
                            start_mouse_y,
                            orig_x,
                            orig_y,
                        } => {
                            let dx = i64::from(mouse.column) - i64::from(start_mouse_x);
                            let dy = i64::from(mouse.row) - i64::from(start_mouse_y);
                            let maybe = app.state.read().await.widgets.get(&widget_id).cloned();
                            if let Some(w) = maybe {
                                let ts = app.clock.tick();
                                app.emit_op(SyncOp::MoveResizeWidget {
                                    id: widget_id,
                                    x: orig_x + dx,
                                    y: orig_y + dy,
                                    width: w.width,
                                    height: w.height,
                                    z_index: w.z_index,
                                    lamport_ts: ts,
                                    node_id: app.node_id.clone(),
                                })
                                .await;
                            }
                        }
                        DragState::Resize {
                            widget_id,
                            start_mouse_x,
                            start_mouse_y,
                            orig_w,
                            orig_h,
                        } => {
                            let dw = i32::from(mouse.column) - i32::from(start_mouse_x);
                            let dh = i32::from(mouse.row) - i32::from(start_mouse_y);
                            let new_w = (i32::from(orig_w) + dw).max(16) as u16;
                            let new_h = (i32::from(orig_h) + dh).max(5) as u16;
                            let maybe = app.state.read().await.widgets.get(&widget_id).cloned();
                            if let Some(w) = maybe {
                                let ts = app.clock.tick();
                                app.emit_op(SyncOp::MoveResizeWidget {
                                    id: widget_id,
                                    x: w.x,
                                    y: w.y,
                                    width: new_w,
                                    height: new_h,
                                    z_index: w.z_index,
                                    lamport_ts: ts,
                                    node_id: app.node_id.clone(),
                                })
                                .await;
                            }
                        }
                    }
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                app.drag = None;
            }
            _ => {}
        },
        AppMode::Text => {
            if let MouseEventKind::Down(MouseButton::Left) = mouse.kind {
                if let Some(wid) = app.selected_widget {
                    let mut guard = app.state.write().await;
                    if let Some(w) = guard.widgets.get_mut(&wid) {
                        if world_col > w.x
                            && world_col < w.x + i64::from(w.width) - 1
                            && world_row > w.y
                            && world_row < w.y + i64::from(w.height) - 1
                        {
                            let inner_r = (world_row - w.y - 1) as usize;
                            let inner_c = (world_col - w.x - 1) as usize;
                            if let WidgetKind::Text {
                                lines,
                                cursor_row,
                                cursor_col,
                                ..
                            } = &mut w.kind
                            {
                                *cursor_row = inner_r.min(lines.len().saturating_sub(1));
                                *cursor_col = inner_c
                                    .min(lines.get(*cursor_row).map_or(0, |l| l.chars().count()));
                            }
                        }
                    }
                }
            }
        }
        AppMode::Shell => {}
    }
}

async fn cycle_selected_widget(app: &mut App) {
    let guard = app.state.read().await;
    let sorted = guard.sorted_widgets();
    if sorted.is_empty() {
        app.selected_widget = None;
        return;
    }
    let next = match app.selected_widget {
        Some(cur) => {
            let pos = sorted.iter().position(|w| w.id == cur).unwrap_or(0);
            sorted[(pos + 1) % sorted.len()].id
        }
        None => sorted[0].id,
    };
    app.selected_widget = Some(next);
}

async fn enter_selected_widget(app: &mut App) {
    let Some(wid) = app.selected_widget else {
        return;
    };
    let guard = app.state.read().await;
    if let Some(w) = guard.widgets.get(&wid) {
        match w.kind {
            WidgetKind::Text { .. } => {
                app.mode = AppMode::Text;
                app.status_message =
                    String::from("Text mode: Ctrl+F formats Markdown tables, Esc exits");
            }
            WidgetKind::Shell { .. } => {
                if !app.sessions.contains_key(&wid) {
                    app.status_message = read_only_message(app, wid).into();
                    return;
                }
                app.mode = AppMode::Shell;
                app.status_message = String::from("Shell mode: Esc exits, double-Esc sends ESC");
            }
            WidgetKind::Code { .. } | WidgetKind::Image { .. } => {
                app.status_message =
                    String::from("Edit code and images in TCanvas using your browser.");
            }
        }
    }
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}
