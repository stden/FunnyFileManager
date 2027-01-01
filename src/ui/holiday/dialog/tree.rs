//! Purpose: Animated illuminated Christmas tree illustration for the Holiday effects studio.

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

const TREE_ROWS: [&str; 9] = [
    "        ★        ",
    "       /▲\\       ",
    "      /●▲✦\\      ",
    "     /▲✦●▲\\     ",
    "    /●▲▲✧●\\    ",
    "   /▲✦●▲✦▲\\   ",
    "  /●▲✧▲●✦▲\\  ",
    "       |█|       ",
    "  [■]  |█|  [■]  ",
];

const BULB_PALETTE: [Color; 4] = [
    Color::Rgb(255, 85, 95),
    Color::Rgb(255, 220, 75),
    Color::Rgb(110, 235, 255),
    Color::Rgb(245, 130, 235),
];

const PINE: Color = Color::Rgb(55, 185, 90);
const TRUNK: Color = Color::Rgb(195, 130, 80);
const STAR_BRIGHT: Color = Color::Rgb(255, 235, 100);
const STAR_WARM: Color = Color::Rgb(235, 180, 55);
const GIFT_LEFT: Color = Color::Rgb(245, 85, 95);
const GIFT_RIGHT: Color = Color::Rgb(90, 220, 140);

pub(super) fn render(f: &mut Frame<'_>, area: Rect, tick: u64, bg: Color) {
    let lines: Vec<Line<'_>> = TREE_ROWS
        .iter()
        .enumerate()
        .map(|(row_idx, row)| render_row(row, row_idx, tick, bg))
        .collect();
    f.render_widget(Paragraph::new(lines).style(Style::default().bg(bg)), area);
}

fn render_row(row: &str, row_idx: usize, tick: u64, bg: Color) -> Line<'static> {
    let spans: Vec<Span<'static>> = row
        .chars()
        .enumerate()
        .map(|(col_idx, ch)| {
            let style = char_style(ch, row_idx, col_idx, tick).bg(bg);
            Span::styled(ch.to_string(), style)
        })
        .collect();
    Line::from(spans)
}

fn char_style(ch: char, row_idx: usize, col_idx: usize, tick: u64) -> Style {
    match ch {
        '★' => {
            let fg = if (tick / 2).is_multiple_of(2) {
                STAR_BRIGHT
            } else {
                STAR_WARM
            };
            Style::default().fg(fg).add_modifier(Modifier::BOLD)
        }
        '●' | '✦' | '✧' => {
            let phase = (tick / 2).wrapping_add(u64::try_from(row_idx + col_idx).unwrap_or(0));
            let idx = usize::try_from(phase % 4).unwrap_or(0);
            let fg = BULB_PALETTE.get(idx).copied().unwrap_or(STAR_BRIGHT);
            Style::default().fg(fg).add_modifier(Modifier::BOLD)
        }
        '|' | '█' => Style::default().fg(TRUNK),
        '[' | '■' | ']' => {
            let fg = if col_idx < 8 { GIFT_LEFT } else { GIFT_RIGHT };
            Style::default().fg(fg).add_modifier(Modifier::BOLD)
        }
        '/' | '\\' | '▲' => Style::default().fg(PINE),
        _ => Style::default(),
    }
}
