use crate::app::{App, AppMode};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;
use tcanvas_core::{classify_text_lines, RgbColor, RoomState, SyntaxTokenKind, Widget, WidgetKind};

const fn to_ratatui_color(c: RgbColor) -> Color {
    Color::Rgb(c.r, c.g, c.b)
}

/// Render the full-screen TCanvas UI: half-block pixel whiteboard, floating widgets,
/// remote collaborator cursors, and bottom status/command bar.
pub fn render_ui(frame: &mut Frame<'_>, app: &App, state: &RoomState, peer_count: usize) {
    let area = frame.area();
    if area.height < 2 || area.width < 10 {
        return;
    }

    let canvas_area = Rect::new(area.x, area.y, area.width, area.height - 1);
    let status_area = Rect::new(area.x, area.y + area.height - 1, area.width, 1);

    // 1. Half-block ('▀') 2D pixel whiteboard
    render_half_block_canvas(frame, canvas_area, app, state);

    // 2. Floating widgets sorted by z_index
    for widget in state.sorted_widgets() {
        let selected = app.selected_widget == Some(widget.id);
        render_widget(frame, canvas_area, app, widget, selected);
    }

    // 3. Remote collaborator cursor badges [Alice]
    render_remote_cursors(frame, canvas_area, app);

    // 4. Bottom status / command / security bar
    render_status_bar(frame, status_area, app, peer_count);
}

fn render_half_block_canvas(frame: &mut Frame<'_>, area: Rect, app: &App, state: &RoomState) {
    let bg_default = app.bg_theme.bg_rgb();
    let grid_dot = app.bg_theme.grid_rgb();
    let buf = frame.buffer_mut();

    for row in 0..area.height {
        let wy_top = app.viewport.offset_y + i64::from(row) * 2;
        let wy_bot = wy_top + 1;
        for col in 0..area.width {
            let wx = app.viewport.offset_x + i64::from(col);
            let default_top = if wx.rem_euclid(8) == 0 && wy_top.rem_euclid(8) == 0 {
                grid_dot
            } else {
                bg_default
            };
            let default_bot = if wx.rem_euclid(8) == 0 && wy_bot.rem_euclid(8) == 0 {
                grid_dot
            } else {
                bg_default
            };
            let top = state.canvas.get_color(wx, wy_top).unwrap_or(default_top);
            let bot = state.canvas.get_color(wx, wy_bot).unwrap_or(default_bot);

            if let Some(cell) = buf.cell_mut((area.x + col, area.y + row)) {
                if top == bot {
                    let c = to_ratatui_color(top);
                    cell.set_char('█').set_fg(c).set_bg(c);
                } else {
                    cell.set_char('▀')
                        .set_fg(to_ratatui_color(top))
                        .set_bg(to_ratatui_color(bot));
                }
            }
        }
    }
}

fn render_widget(
    frame: &mut Frame<'_>,
    canvas_area: Rect,
    app: &App,
    widget: &Widget,
    selected: bool,
) {
    let sx = widget.x - app.viewport.offset_x;
    let sy = widget.y - (app.viewport.offset_y / 2);

    let x0 = sx.max(0);
    let y0 = sy.max(0);
    let x1 = (sx + i64::from(widget.width)).min(i64::from(canvas_area.width));
    let y1 = (sy + i64::from(widget.height)).min(i64::from(canvas_area.height));
    if x1 <= x0 + 2 || y1 <= y0 + 2 {
        return;
    }

    let rect = Rect::new(
        canvas_area.x + x0 as u16,
        canvas_area.y + y0 as u16,
        (x1 - x0) as u16,
        (y1 - y0) as u16,
    );

    frame.render_widget(Clear, rect);

    let border_color = if selected { Color::Cyan } else { Color::Gray };
    let title = match &widget.kind {
        WidgetKind::Text { title, .. } => format!(" {title} [Text] "),
        WidgetKind::Shell {
            title, owner_name, ..
        } => {
            if app.offline_shells.contains(&widget.id) {
                format!(" [Offline · read-only] @{owner_name} {title} ")
            } else {
                let status = if app.sessions.contains_key(&widget.id) {
                    "Live"
                } else {
                    "Snapshot"
                };
                format!(" {title} [@{owner_name} · {status}] ")
            }
        }
        WidgetKind::Code {
            title, language, ..
        } => format!(" {title} [{language}] "),
        WidgetKind::Image { title, .. } => format!(" {title} [Image] "),
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(Color::Rgb(24, 26, 34)));

    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    match &widget.kind {
        WidgetKind::Text {
            lines,
            cursor_row,
            cursor_col,
            ..
        } => {
            let styled = classify_text_lines(lines);
            let mut rendered_lines: Vec<Line<'_>> = Vec::with_capacity(styled.len());
            for (r_idx, spans) in styled.iter().enumerate() {
                let mut line_spans: Vec<Span<'_>> = spans
                    .iter()
                    .map(|sp| Span::styled(sp.text.clone(), token_style(sp.kind)))
                    .collect();
                if selected && app.mode == AppMode::Text && r_idx == *cursor_row {
                    line_spans.push(Span::styled(
                        format!("  [ln {}, col {}]", cursor_row + 1, cursor_col + 1),
                        Style::default().fg(Color::DarkGray),
                    ));
                }
                rendered_lines.push(Line::from(line_spans));
            }
            frame.render_widget(Paragraph::new(rendered_lines), inner);
        }
        WidgetKind::Shell { screen_lines, .. } => {
            let lines: Vec<Line<'_>> = screen_lines
                .iter()
                .take(inner.height as usize)
                .map(|l| Line::from(Span::styled(l.clone(), Style::default().fg(Color::Green))))
                .collect();
            frame.render_widget(Paragraph::new(lines), inner);
        }
        WidgetKind::Code { lines, .. } => {
            let rendered: Vec<Line<'_>> = lines
                .iter()
                .take(inner.height as usize)
                .map(|l| Line::from(Span::styled(l.clone(), Style::default().fg(Color::Cyan))))
                .collect();
            frame.render_widget(Paragraph::new(rendered), inner);
        }
        WidgetKind::Image { filename, pins, .. } => {
            let msg = format!(
                "[Image: {filename} ({} pins) — view in Desktop UI]",
                pins.len()
            );
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    msg,
                    Style::default().fg(Color::Magenta),
                ))),
                inner,
            );
        }
    }

    // Draw bottom-right resize handle '◢'
    if x1 == sx + i64::from(widget.width) && y1 == sy + i64::from(widget.height) {
        if let Some(cell) = frame
            .buffer_mut()
            .cell_mut((rect.x + rect.width - 1, rect.y + rect.height - 1))
        {
            cell.set_char('◢').set_fg(border_color);
        }
    }
}

fn render_remote_cursors(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let buf = frame.buffer_mut();
    for cursor in app.remote_cursors.values() {
        let sx = cursor.x - app.viewport.offset_x;
        let sy = cursor.y - (app.viewport.offset_y / 2);
        if sx < 0 || sy < 0 || sx >= i64::from(area.width) || sy >= i64::from(area.height) {
            continue;
        }
        let badge = format!("[{}]", cursor.user_name);
        let color = to_ratatui_color(cursor.color);
        for (i, ch) in badge.chars().enumerate() {
            let cx = sx + i as i64;
            if cx >= i64::from(area.width) {
                break;
            }
            if let Some(cell) = buf.cell_mut((area.x + cx as u16, area.y + sy as u16)) {
                cell.set_char(ch).set_fg(Color::Black).set_bg(color);
            }
        }
    }
}

fn render_status_bar(frame: &mut Frame<'_>, area: Rect, app: &App, peer_count: usize) {
    let line = if let Some(req) = &app.pending_shell_auth {
        Line::from(Span::styled(
            format!(
                "[SECURITY] {} requests a shared shell on your machine. Press [Y] to Allow or [N] to Deny.",
                req.requester_name
            ),
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ))
    } else if let Some(cmd) = &app.command_input {
        Line::from(vec![
            Span::styled(
                ":",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(cmd.clone()),
        ])
    } else {
        let mode_color = match app.mode {
            AppMode::Command => Color::Blue,
            AppMode::Canvas => Color::Magenta,
            AppMode::Text => Color::Green,
            AppMode::Shell => Color::Yellow,
        };
        let info = format!(
            " {} | {} | Cam({},{}) | Brush:{}x{} | Peers:{} | {}",
            app.mode.banner(),
            app.user_name,
            app.viewport.offset_x,
            app.viewport.offset_y / 2,
            app.brush_size,
            app.brush_size,
            peer_count,
            app.status_message
        );
        let status = Span::styled(
            info,
            Style::default()
                .fg(Color::White)
                .bg(mode_color)
                .add_modifier(Modifier::BOLD),
        );
        // Leave the full row to commands, authorization prompts and long status messages.
        let brand = Style::default()
            .bg(Color::Rgb(9, 11, 16))
            .add_modifier(Modifier::BOLD);
        let mark = Line::from(vec![
            Span::styled(" T_", brand.fg(Color::Rgb(45, 212, 191))),
            Span::styled(" TCanvas ", brand.fg(Color::Rgb(237, 243, 251))),
        ]);
        if status.width() + mark.width() <= usize::from(area.width) {
            frame.render_widget(mark.right_aligned(), area);
        }
        Line::from(status)
    };

    frame.render_widget(Paragraph::new(line), area);
}

const fn token_style(kind: SyntaxTokenKind) -> Style {
    match kind {
        SyntaxTokenKind::Plain => Style::new().fg(Color::White),
        SyntaxTokenKind::Keyword => Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        SyntaxTokenKind::TypeName => Style::new().fg(Color::Cyan),
        SyntaxTokenKind::StringLit => Style::new().fg(Color::Green),
        SyntaxTokenKind::NumberLit => Style::new().fg(Color::Yellow),
        SyntaxTokenKind::Comment => Style::new().fg(Color::DarkGray),
        SyntaxTokenKind::Heading => Style::new()
            .fg(Color::LightBlue)
            .add_modifier(Modifier::BOLD),
        SyntaxTokenKind::TablePipe => Style::new().fg(Color::Cyan),
    }
}
