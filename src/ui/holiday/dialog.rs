//! Purpose: Interactive Christmas & New Year effects studio modal renderer.

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use super::garland;
use crate::models::{HolidayDialog, HolidayIntensity, HolidayMode, HolidayState};
use crate::mouse::DialogMouse;

mod buttons;
mod tree;

const GROUND_BG: Color = Color::Rgb(12, 26, 72);
pub(super) const TEXT_FG: Color = Color::Rgb(240, 246, 255);
pub(super) const GOLD_FG: Color = Color::Rgb(255, 220, 85);
pub(super) const ACTIVE_BG: Color = Color::Rgb(30, 95, 130);
const MUTED_FG: Color = Color::Rgb(155, 195, 235);

pub(super) fn render(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    dialog: &HolidayDialog,
    holiday: HolidayState,
) {
    let screen = f.area();
    if screen.width < 26 || screen.height < 11 {
        tracker.clear();
        return;
    }
    let area = centered_box(screen, tracker.offset);
    tracker.area = Some(area);
    tracker.covered = None;
    render_frame(f, area, holiday);
    let inner = Rect::new(
        area.x.saturating_add(2),
        area.y.saturating_add(1),
        area.width.saturating_sub(4),
        area.height.saturating_sub(2),
    );
    render_header(f, inner, dialog);
    render_body(f, tracker, inner, dialog, holiday);
    buttons::render(f, tracker, inner);
}

fn centered_box(screen: Rect, offset: (i32, i32)) -> Rect {
    let width = screen.width.clamp(26, 72);
    let height = screen.height.clamp(11, 16);
    let base_x = i32::from(screen.x) + i32::from(screen.width.saturating_sub(width)) / 2;
    let base_y = i32::from(screen.y) + i32::from(screen.height.saturating_sub(height)) / 2;
    let max_x = i32::from(screen.x + screen.width.saturating_sub(width));
    let max_y = i32::from(screen.y + screen.height.saturating_sub(height));
    let x = u16::try_from((base_x + offset.0).clamp(i32::from(screen.x), max_x)).unwrap_or(0);
    let y = u16::try_from((base_y + offset.1).clamp(i32::from(screen.y), max_y)).unwrap_or(0);
    Rect::new(x, y, width, height)
}

fn render_frame(f: &mut Frame<'_>, area: Rect, holiday: HolidayState) {
    let base = Style::default().bg(GROUND_BG).fg(TEXT_FG);
    f.render_widget(Clear, area);
    f.render_widget(Paragraph::new("").style(base), area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .title(Line::from(" ★ Christmas & New Year Studio ✦ ").centered())
        .border_style(Style::default().fg(GOLD_FG).bg(GROUND_BG))
        .style(base);
    f.render_widget(block, area);
    garland::decorate_border_row(
        f.buffer_mut(),
        area.x,
        area.x.saturating_add(area.width),
        area.y,
        holiday.tick.get(),
    );
}

fn render_header(f: &mut Frame<'_>, inner: Rect, dialog: &HolidayDialog) {
    let style = Style::default()
        .fg(GOLD_FG)
        .bg(GROUND_BG)
        .add_modifier(Modifier::BOLD);
    let header = Rect::new(inner.x, inner.y, inner.width, 1);
    f.render_widget(
        Paragraph::new(Line::from(dialog.date.greeting()).centered()).style(style),
        header,
    );
}

fn render_body(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    inner: Rect,
    dialog: &HolidayDialog,
    holiday: HolidayState,
) {
    let list_x = if inner.width >= 54 && inner.height >= 12 {
        let tree_area = Rect::new(inner.x, inner.y.saturating_add(2), 18, 9);
        tree::render(f, tree_area, holiday.tick.get(), GROUND_BG);
        inner.x.saturating_add(20)
    } else {
        inner.x
    };
    let list_w = inner.x.saturating_add(inner.width).saturating_sub(list_x);
    let rows_y = inner.y.saturating_add(2);
    render_mode_rows(f, tracker, Rect::new(list_x, rows_y, list_w, 5), dialog);
    if rows_y.saturating_add(7) < inner.y.saturating_add(inner.height) {
        render_intensity_row(
            f,
            Rect::new(list_x, rows_y.saturating_add(6), list_w, 1),
            holiday.intensity,
        );
    }
}

fn render_mode_rows(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    area: Rect,
    dialog: &HolidayDialog,
) {
    tracker.body = Some(Rect::new(
        area.x,
        area.y,
        area.width,
        area.height.saturating_add(2),
    ));
    tracker.first_body_row = 0;
    let lines: Vec<Line<'_>> = HolidayMode::ALL
        .iter()
        .enumerate()
        .map(|(idx, mode)| {
            let selected = idx == dialog.selected;
            let marker = if selected { "[•] " } else { "[ ] " };
            let style = if selected {
                Style::default()
                    .fg(GOLD_FG)
                    .bg(ACTIVE_BG)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(TEXT_FG).bg(GROUND_BG)
            };
            Line::from(Span::styled(format!("{marker}{}", mode.label()), style))
        })
        .collect();
    f.render_widget(
        Paragraph::new(lines).style(Style::default().bg(GROUND_BG)),
        area,
    );
}

fn render_intensity_row(f: &mut Frame<'_>, area: Rect, intensity: HolidayIntensity) {
    let text = Line::from(vec![
        Span::styled("Intensity: ", Style::default().fg(MUTED_FG).bg(GROUND_BG)),
        Span::styled(
            format!("◀ {} ▶", intensity.label()),
            Style::default()
                .fg(GOLD_FG)
                .bg(GROUND_BG)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "  (←/→, Space: Burst)",
            Style::default().fg(MUTED_FG).bg(GROUND_BG),
        ),
    ]);
    f.render_widget(
        Paragraph::new(text).style(Style::default().bg(GROUND_BG)),
        area,
    );
}
