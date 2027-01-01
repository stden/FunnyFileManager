//! Purpose: Firework color palettes, burst ray table, and twinkling night starfield.

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

pub(super) const SPOKES: [(i32, i32); 12] = [
    (100, 0),
    (87, 50),
    (50, 87),
    (0, 100),
    (-50, 87),
    (-87, 50),
    (-100, 0),
    (-87, -50),
    (-50, -87),
    (0, -100),
    (50, -87),
    (87, -50),
];

pub(super) const PALETTES: [(Color, Color, Color); 5] = [
    (
        Color::Rgb(255, 225, 95),
        Color::Rgb(255, 165, 65),
        Color::Rgb(215, 145, 80),
    ),
    (
        Color::Rgb(255, 95, 130),
        Color::Rgb(255, 190, 210),
        Color::Rgb(235, 125, 150),
    ),
    (
        Color::Rgb(90, 235, 255),
        Color::Rgb(210, 250, 255),
        Color::Rgb(110, 185, 220),
    ),
    (
        Color::Rgb(235, 120, 255),
        Color::Rgb(255, 215, 255),
        Color::Rgb(205, 130, 235),
    ),
    (
        Color::Rgb(110, 245, 145),
        Color::Rgb(220, 255, 180),
        Color::Rgb(115, 200, 140),
    ),
];

pub(super) fn render_starfield(buf: &mut Buffer, area: Rect, tick: u64, ground: Color) {
    let star_limit = area.y.saturating_add(area.height / 2);
    for y in area.y.saturating_add(1)..star_limit {
        for x in area.x..area.x.saturating_add(area.width) {
            paint_star(buf, ground, (x, y), tick);
        }
    }
}

fn paint_star(buf: &mut Buffer, ground: Color, (x, y): (u16, u16), tick: u64) {
    let h = u64::from(x)
        .wrapping_mul(37)
        .wrapping_add(u64::from(y).wrapping_mul(83));
    if !h.is_multiple_of(59) {
        return;
    }
    let cell = &mut buf[(x, y)];
    if cell.symbol() != " " || cell.bg != ground {
        return;
    }
    let twinkle = (h.wrapping_add(tick / 3)).is_multiple_of(4);
    let (ch, color) = if twinkle {
        ('✧', PALETTES[0].0)
    } else {
        ('·', Color::Rgb(115, 145, 200))
    };
    cell.set_char(ch).set_fg(color);
}
