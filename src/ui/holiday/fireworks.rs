//! Purpose: Celebratory New Year sky fireworks with rising comets and multi-ring bursts.

use ratatui::{buffer::Buffer, layout::Rect, style::Color, Frame};

mod sky;

use crate::models::{AnimationTick, HolidayState};

use sky::{PALETTES, SPOKES};

const CYCLE_LEN: u64 = 18;

pub(super) fn render(f: &mut Frame<'_>, state: HolidayState, area: Rect, ground: Color) {
    let sky_h = i32::from(area.height.saturating_sub(3));
    let sky_w = i32::from(area.width);
    if sky_h < 6 || sky_w < 16 {
        return;
    }
    let buf = f.buffer_mut();
    let tick = state.tick.get();
    sky::render_starfield(buf, area, tick, ground);

    for slot in 0..state.intensity.firework_slots() {
        let phase_offset = u64::try_from(slot).unwrap_or(0).saturating_mul(6);
        let shifted = tick.wrapping_add(phase_offset);
        let cycle = shifted / CYCLE_LEN;
        let phase = shifted % CYCLE_LEN;
        let seed = cycle.wrapping_mul(131).wrapping_add(phase_offset * 17);
        let span_w = u64::try_from((sky_w - 12).max(1)).unwrap_or(1);
        let cx = i32::from(area.x) + 6 + i32::try_from(seed % span_w).unwrap_or(0);
        let apex_span = u64::try_from((sky_h / 2).max(2)).unwrap_or(2);
        let apex_y = i32::from(area.y) + 2 + i32::try_from((seed / 7) % apex_span).unwrap_or(0);
        let palette = PALETTES
            .get(usize::try_from(seed % 5).unwrap_or(0))
            .copied()
            .unwrap_or(PALETTES[0]);
        render_shell(buf, area, ground, (cx, apex_y, sky_h), phase, palette);
    }

    if let Some(origin) = state.burst_origin_tick {
        render_manual_burst(buf, area, ground, state.tick, origin);
    }
}

fn render_manual_burst(
    buf: &mut Buffer,
    area: Rect,
    ground: Color,
    tick: AnimationTick,
    origin: AnimationTick,
) {
    let phase = tick.get().saturating_sub(origin.get());
    let cx = i32::from(area.x) + i32::from(area.width) / 2;
    let apex_y = i32::from(area.y) + i32::from(area.height) / 3;
    let sky_h = i32::from(area.height.saturating_sub(3));
    render_shell(
        buf,
        area,
        ground,
        (cx, apex_y, sky_h),
        phase.min(CYCLE_LEN - 1),
        PALETTES[0],
    );
}

fn render_shell(
    buf: &mut Buffer,
    area: Rect,
    ground: Color,
    geom: (i32, i32, i32),
    phase: u64,
    palette: (Color, Color, Color),
) {
    let (cx, apex_y, sky_h) = geom;
    if phase < 5 {
        let bottom = i32::from(area.y) + sky_h;
        let climb = (bottom - apex_y).max(1) * i32::try_from(phase + 1).unwrap_or(1) / 5;
        let y = bottom - climb;
        put_spark(buf, area, ground, (cx, y), '•', palette.0);
        put_spark(buf, area, ground, (cx, y + 1), '│', palette.1);
        put_spark(buf, area, ground, (cx, y + 2), ':', palette.2);
        return;
    }
    render_explosion(buf, area, ground, (cx, apex_y), phase, palette);
}

fn render_explosion(
    buf: &mut Buffer,
    area: Rect,
    ground: Color,
    center: (i32, i32),
    phase: u64,
    palette: (Color, Color, Color),
) {
    let (cx, apex_y) = center;
    let age = i32::try_from(phase - 5).unwrap_or(0);
    let droop = age / 3;
    let radius = (age + 1).min(6);
    let (glyph, color) = if phase < 10 {
        ('✦', palette.0)
    } else if phase < 14 {
        ('*', palette.1)
    } else {
        ('·', palette.2)
    };
    put_spark(buf, area, ground, (cx, apex_y), '✶', palette.1);
    for &(dx, dy) in &SPOKES {
        let sx = cx + (dx * radius * 2) / 100;
        let sy = apex_y + (dy * radius) / 100 + droop;
        put_spark(buf, area, ground, (sx, sy), glyph, color);
        if phase < 12 {
            let inner_x = cx + (dx * radius) / 120;
            let inner_y = apex_y + (dy * radius) / 220 + droop / 2;
            put_spark(buf, area, ground, (inner_x, inner_y), '°', palette.1);
        }
    }
}

fn put_spark(
    buf: &mut Buffer,
    area: Rect,
    ground: Color,
    pos: (i32, i32),
    glyph: char,
    color: Color,
) {
    let (Ok(x), Ok(y)) = (u16::try_from(pos.0), u16::try_from(pos.1)) else {
        return;
    };
    if !area.contains((x, y).into()) {
        return;
    }
    let cell = &mut buf[(x, y)];
    if cell.symbol() == " " && cell.bg == ground {
        cell.set_char(glyph).set_fg(color);
    }
}
