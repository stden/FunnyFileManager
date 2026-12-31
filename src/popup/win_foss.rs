//! Purpose: Keyboard routing for the Windows open-source alternatives overlay (`:winfoss`).

use crossterm::event::{KeyCode, KeyModifiers};

use crate::models::win_foss::WinFossMode;
use crate::models::{App, Confirm, RowMotion};
use crate::ops::win_foss as op;

const PAGE_SIZE: usize = crate::models::WinFossDialog::VISIBLE_ROWS;

/// Processes a key event when `Overlay::WinFoss` is active.
pub(super) fn process(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> bool {
    let Some(mode) = op::current_mode(app) else {
        return false;
    };
    let plain = modifiers.is_empty() || modifiers == KeyModifiers::SHIFT;
    match mode {
        WinFossMode::List => process_list(app, code, plain),
        WinFossMode::Detail => process_detail(app, code, plain),
        WinFossMode::ConfirmInstall { .. } => process_confirm(app, code, plain),
    }
    true
}

fn process_list(app: &mut App, code: KeyCode, plain: bool) {
    match code {
        KeyCode::Up => op::move_cursor(app, RowMotion::Previous),
        KeyCode::Down => op::move_cursor(app, RowMotion::Next),
        KeyCode::PageUp => op::move_cursor(app, RowMotion::PageUp(PAGE_SIZE)),
        KeyCode::PageDown => op::move_cursor(app, RowMotion::PageDown(PAGE_SIZE)),
        KeyCode::Home => op::move_cursor(app, RowMotion::First),
        KeyCode::End => op::move_cursor(app, RowMotion::Last),
        KeyCode::Enter => op::open_detail(app),
        KeyCode::Tab => op::cycle_filter(app),
        KeyCode::Char('f' | 'F') if plain => op::cycle_filter(app),
        KeyCode::Char('i' | 'I') if plain => op::request_install(app),
        KeyCode::F(2) => op::export_report(app),
        KeyCode::Char('e' | 'E') if plain => op::export_report(app),
        KeyCode::F(5) => op::rescan(app),
        KeyCode::Char('r' | 'R') if plain => op::rescan(app),
        KeyCode::Esc | KeyCode::F(10) => op::close(app),
        KeyCode::Char('c' | 'C') if plain => op::close(app),
        _ => {}
    }
}

fn process_detail(app: &mut App, code: KeyCode, plain: bool) {
    match code {
        KeyCode::Enter => op::request_install(app),
        KeyCode::Char('i' | 'I') if plain => op::request_install(app),
        KeyCode::Esc | KeyCode::F(10) | KeyCode::Backspace => op::back_to_list(app),
        KeyCode::Char('b' | 'B') if plain => op::back_to_list(app),
        _ => {}
    }
}

fn process_confirm(app: &mut App, code: KeyCode, plain: bool) {
    match code {
        KeyCode::Esc | KeyCode::F(10) => op::back_to_list(app),
        KeyCode::Char('y' | 'Y') if plain => op::answer_confirm(app, Confirm::Yes),
        KeyCode::Char('n' | 'N') if plain => op::answer_confirm(app, Confirm::No),
        KeyCode::Tab | KeyCode::BackTab | KeyCode::Left | KeyCode::Right if plain => {
            op::toggle_confirm(app);
        }
        KeyCode::Enter => op::confirm_install(app),
        _ => {}
    }
}

#[cfg(test)]
mod tests;
