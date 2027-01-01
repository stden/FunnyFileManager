//! Purpose: Parallax falling winter snow and frosted border crystals on empty panel cells.

use ratatui::{buffer::Buffer, layout::Rect, style::Color, Frame};

use crate::models::{HolidayIntensity, HolidayState};

const NEAR_COLOR: Color = Color::Rgb(245, 250, 255);
const MID_COLOR: Color = Color::Rgb(190, 228, 255);
const FAR_COLOR: Color = Color::Rgb(135, 185, 235);
const FROST_COLOR: Color = Color::Rgb(175, 220, 255);

pub(super) fn render(f: &mut Frame<'_>, state: HolidayState, area: Rect, ground: Color) {
    let bottom = area.y.saturating_add(area.height.saturating_sub(2));
    let tick = state.tick.get();
    let buf = f.buffer_mut();
    let divisor = state.intensity.snow_divisor();

    for y in area.y.saturating_add(1)..bottom {
        for x in area.x..area.x.saturating_add(area.width) {
            if let Some((glyph, fg)) = snowflake_at(x, y, tick, divisor, state.intensity) {
                set_if_empty(buf, ground, (x, y), glyph, fg);
            }
        }
    }
    render_frost_edge(buf, area, bottom, tick, ground);
}

fn set_if_empty(buf: &mut Buffer, ground: Color, pos: (u16, u16), glyph: char, fg: Color) {
    let cell = &mut buf[pos];
    if cell.symbol() == " " && cell.bg == ground {
        cell.set_char(glyph).set_fg(fg);
    }
}

fn snowflake_at(
    x: u16,
    y: u16,
    tick: u64,
    divisor: u64,
    intensity: HolidayIntensity,
) -> Option<(char, Color)> {
    for layer in 0_u64..3 {
        let speed = 1 + (layer / 2);
        let sx = match ((tick / 4).wrapping_add(layer * 3)) % 4 {
            0 => u64::from(x).wrapping_add(1),
            2 => u64::from(x).wrapping_sub(1),
            _ => u64::from(x),
        };
        let sy = u64::from(y).wrapping_sub(tick.wrapping_mul(speed));
        let hash = mix(sx.wrapping_add(layer * 31), sy.wrapping_add(layer * 17));
        let gap = divisor.saturating_add(layer * 7);
        if hash.is_multiple_of(gap) {
            return Some(layer_glyph(layer, hash, intensity));
        }
    }
    None
}

const fn layer_glyph(layer: u64, seed: u64, intensity: HolidayIntensity) -> (char, Color) {
    match layer {
        0 => (if seed.is_multiple_of(2) { '·' } else { '˙' }, FAR_COLOR),
        1 => (if seed.is_multiple_of(3) { '✧' } else { '*' }, MID_COLOR),
        _ => {
            let ch = match (seed % 3, intensity) {
                (0, HolidayIntensity::Blizzard) => '❄',
                (0, _) => '✶',
                (1, _) => '❅',
                _ => '*',
            };
            (ch, NEAR_COLOR)
        }
    }
}

fn render_frost_edge(buf: &mut Buffer, area: Rect, bottom: u16, tick: u64, ground: Color) {
    let frost_y = bottom.saturating_sub(2);
    for x in area.x..area.x.saturating_add(area.width) {
        let seed = mix(u64::from(x), 719);
        if seed.is_multiple_of(5) {
            let ch = if (seed.wrapping_add(tick / 5)).is_multiple_of(2) {
                '·'
            } else {
                '⣀'
            };
            set_if_empty(buf, ground, (x, frost_y), ch, FROST_COLOR);
        }
    }
}

const fn mix(a: u64, b: u64) -> u64 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 27)
}
