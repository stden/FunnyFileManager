//! Purpose: Ambient Christmas & New Year effects and interactive studio modal renderer.

use ratatui::{layout::Rect, style::Color, Frame};

use super::{palette, FAR_BLUE};
use crate::command::language::SettingsPage;
use crate::models::{App, HolidayDialog, HolidayState};
use crate::mouse::DialogMouse;

mod dialog;
mod fireworks;
mod garland;
mod snow;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_dialog;

const WINTER_NIGHT: Color = Color::Rgb(8, 22, 62);

/// Paint twinkling garlands, snowfall, fireworks, and winter tint on idle canvas cells.
pub(super) fn render_ambient(f: &mut Frame<'_>, app: &App, area: Rect) {
    if !app.holiday.is_active() || area.width < 12 || area.height < 6 {
        return;
    }
    let ground = panel_ground(app);
    let mode = app.holiday.mode;
    if mode.has_winter_tint() && ground == WINTER_NIGHT {
        tint_winter_ground(f);
    }
    if mode.has_fireworks() {
        fireworks::render(f, app.holiday, area, ground);
    }
    if mode.has_snow() {
        snow::render(f, app.holiday, area, ground);
    }
    if mode.has_garland() {
        garland::render(f, app.holiday, app.view, area);
    }
}

/// Draw the interactive Christmas & New Year effects studio modal.
pub(super) fn render_dialog(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    dialog_state: &HolidayDialog,
    holiday: HolidayState,
) {
    dialog::render(f, tracker, dialog_state, holiday);
}

fn panel_ground(app: &App) -> Color {
    match app.settings.get(SettingsPage::Colors) {
        "black" => palette::BLACK_BACKGROUND,
        "gray" => palette::GRAY_BACKGROUND,
        _ => WINTER_NIGHT,
    }
}

fn tint_winter_ground(f: &mut Frame<'_>) {
    for cell in &mut f.buffer_mut().content {
        if cell.bg == FAR_BLUE {
            cell.set_bg(WINTER_NIGHT);
        }
    }
}
