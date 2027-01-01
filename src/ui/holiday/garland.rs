//! Purpose: Animated Christmas fairy lights on panel frames and menu-bar charm.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    Frame,
};

use crate::models::{HolidayState, ViewMode};

const BULB_COLORS: [Color; 5] = [
    Color::Rgb(255, 215, 70),
    Color::Rgb(255, 90, 95),
    Color::Rgb(95, 235, 130),
    Color::Rgb(110, 235, 255),
    Color::Rgb(245, 130, 235),
];

const GOLD_BRIGHT: Color = Color::Rgb(255, 230, 95);
const GOLD_SOFT: Color = Color::Rgb(230, 175, 55);
const MENU_SNOW: Color = Color::Rgb(190, 235, 255);

pub(super) fn render(f: &mut Frame<'_>, state: HolidayState, view: ViewMode, area: Rect) {
    let buf = f.buffer_mut();
    let tick = state.tick.get();
    render_menu_charm(buf, area, tick);
    if view == ViewMode::Panels && area.height >= 4 {
        decorate_border_row(
            buf,
            area.x,
            area.x.saturating_add(area.width),
            area.y.saturating_add(1),
            tick,
        );
    }
}

pub(super) fn decorate_border_row(buf: &mut Buffer, start_x: u16, end_x: u16, y: u16, tick: u64) {
    let phase = tick / 2;
    for x in start_x..end_x {
        decorate_frame_cell(&mut buf[(x, y)], x, tick, phase);
    }
}

fn render_menu_charm(buf: &mut Buffer, area: Rect, tick: u64) {
    let y = area.y;
    let start = area.x.saturating_add(48);
    let end = area.x.saturating_add(area.width.saturating_sub(11));
    if end <= start {
        return;
    }
    let phase = tick / 3;
    for x in start..end {
        let cell = &mut buf[(x, y)];
        let slot = u64::from(x).wrapping_add(phase);
        if cell.symbol() == " " && slot.is_multiple_of(7) {
            let (glyph, color) = if (slot / 7).is_multiple_of(2) {
                ('❄', MENU_SNOW)
            } else {
                ('✦', GOLD_BRIGHT)
            };
            cell.set_char(glyph).set_fg(color);
        }
    }
}

fn decorate_frame_cell(cell: &mut ratatui::buffer::Cell, x: u16, tick: u64, phase: u64) {
    match cell.symbol() {
        "╔" | "╗" => {
            let star = (tick.wrapping_add(u64::from(x))).is_multiple_of(4);
            cell.set_char(if star { '★' } else { '✦' })
                .set_fg(if star { GOLD_BRIGHT } else { GOLD_SOFT })
                .set_style(Style::default().add_modifier(Modifier::BOLD));
        }
        "═" if (u64::from(x).wrapping_add(phase)).is_multiple_of(3) => {
            let idx = usize::try_from((u64::from(x) / 3).wrapping_add(phase) % 5).unwrap_or(0);
            let color = BULB_COLORS.get(idx).copied().unwrap_or(GOLD_BRIGHT);
            let bulb = if (u64::from(x).wrapping_add(phase)).is_multiple_of(6) {
                '●'
            } else {
                '✦'
            };
            cell.set_char(bulb).set_fg(color);
        }
        _ => {}
    }
}
