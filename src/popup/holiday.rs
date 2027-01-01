//! Purpose: Keyboard and mouse-translated input handling for the Holiday effects studio modal.

use crossterm::event::{KeyCode, KeyModifiers};

use crate::models::{App, HolidayDialog, HolidayMode, HolidayState, Overlay};
use crate::status::Status;

#[cfg(test)]
mod tests;

pub(super) fn process(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> bool {
    let plain = !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let Overlay::Holiday(dialog) = &mut app.overlay else {
        return false;
    };
    if matches!(code, KeyCode::Enter | KeyCode::Esc) || (code == KeyCode::Char('q') && plain) {
        finish(app);
        return true;
    }
    handle_key(dialog, &mut app.holiday, code, plain);
    true
}

fn handle_key(dialog: &mut HolidayDialog, holiday: &mut HolidayState, code: KeyCode, plain: bool) {
    match code {
        KeyCode::Up => apply_mode(holiday, dialog.move_by(-1)),
        KeyCode::Char('k') if plain => apply_mode(holiday, dialog.move_by(-1)),
        KeyCode::Down => apply_mode(holiday, dialog.move_by(1)),
        KeyCode::Char('j') if plain => apply_mode(holiday, dialog.move_by(1)),
        KeyCode::Left | KeyCode::BackTab => holiday.intensity = holiday.intensity.prev(),
        KeyCode::Right | KeyCode::Tab => holiday.intensity = holiday.intensity.next(),
        KeyCode::Char('i') if plain => holiday.intensity = holiday.intensity.next(),
        KeyCode::Char(' ') if plain => trigger_burst(dialog, holiday),
        KeyCode::Char(digit @ '1'..='5') if plain => select_digit(dialog, holiday, digit),
        _ => {}
    }
}

fn select_digit(dialog: &mut HolidayDialog, holiday: &mut HolidayState, digit: char) {
    let index = match digit {
        '1' => 0,
        '2' => 1,
        '3' => 2,
        '4' => 3,
        _ => 4,
    };
    let mode = HolidayMode::ALL.get(index).copied().unwrap_or_default();
    dialog.selected = index;
    apply_mode(holiday, mode);
}

fn apply_mode(holiday: &mut HolidayState, mode: HolidayMode) {
    holiday.mode = mode;
    if mode.has_fireworks() {
        holiday.trigger_burst();
    }
}

fn trigger_burst(dialog: &mut HolidayDialog, holiday: &mut HolidayState) {
    if !holiday.mode.has_fireworks() {
        select_digit(dialog, holiday, '1');
    }
    holiday.trigger_burst();
}

fn finish(app: &mut App) {
    app.close_overlay();
    app.set_status(Status::CommandOutput(format!(
        "Holiday effects: {} ({})",
        app.holiday.mode.short_label(),
        app.holiday.intensity.label()
    )));
}
