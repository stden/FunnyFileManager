//! Purpose: Key handling for the Windows Optimizations overlay (`:winopt`).

use crossterm::event::{KeyCode, KeyModifiers};

use crate::models::win_opt::{WinOptAction, WinOptField, WinOptMode};
use crate::models::{App, Confirm};
use crate::ops::win_opt as op;

/// Processes a key event when `Overlay::WinOpt` is active.
pub(super) fn process(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> bool {
    let Some((mode, field)) = op::current_state(app) else {
        return false;
    };
    let plain = modifiers.is_empty() || modifiers == KeyModifiers::SHIFT;
    match mode {
        WinOptMode::Checklist => process_checklist(app, field, code, plain),
        WinOptMode::Confirm { .. } => process_confirm(app, code, plain),
    }
    true
}

fn process_checklist(app: &mut App, field: WinOptField, code: KeyCode, plain: bool) {
    match code {
        KeyCode::Esc | KeyCode::F(10) => op::cancel(app),
        KeyCode::F(5) => op::refresh(app),
        KeyCode::Char(' ') => op::space_checked(app),
        KeyCode::Char('s' | 'S') if plain => op::apply_safe_preset(app),
        KeyCode::Char('a' | 'A') if plain => op::request_action(app, WinOptAction::Apply),
        KeyCode::Char('r' | 'R') if plain => op::request_action(app, WinOptAction::Revert),
        KeyCode::Char('c' | 'C') if plain => op::cancel(app),
        KeyCode::Down | KeyCode::Tab => op::move_focus(app, true),
        KeyCode::Up | KeyCode::BackTab => op::move_focus(app, false),
        KeyCode::Right if !matches!(field, WinOptField::Item(_)) => op::move_focus(app, true),
        KeyCode::Left if !matches!(field, WinOptField::Item(_)) => op::move_focus(app, false),
        KeyCode::Enter => activate_field(app, field),
        _ => {}
    }
}

fn activate_field(app: &mut App, field: WinOptField) {
    match field {
        WinOptField::Item(_) => op::toggle_and_advance(app),
        WinOptField::SafePreset => op::apply_safe_preset(app),
        WinOptField::Apply => op::request_action(app, WinOptAction::Apply),
        WinOptField::Revert => op::request_action(app, WinOptAction::Revert),
        WinOptField::Cancel => op::cancel(app),
    }
}

fn process_confirm(app: &mut App, code: KeyCode, plain: bool) {
    match code {
        KeyCode::Esc | KeyCode::F(10) => op::dismiss_confirm(app),
        KeyCode::Char('y' | 'Y') if plain => op::answer_confirm(app, Confirm::Yes),
        KeyCode::Char('n' | 'N') if plain => op::answer_confirm(app, Confirm::No),
        KeyCode::Tab | KeyCode::BackTab | KeyCode::Left | KeyCode::Right if plain => {
            op::toggle_confirm(app);
        }
        KeyCode::Enter => op::confirm_selected(app),
        _ => {}
    }
}

#[cfg(test)]
mod tests;
