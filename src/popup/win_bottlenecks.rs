//! Purpose: Key handling for the Windows Performance Bottlenecks overlay (`:winbottlenecks`).

use crossterm::event::{KeyCode, KeyModifiers};

use crate::models::win_bottlenecks::{
    BottleneckField, BottleneckMode, BottleneckWork, FocusDirection,
};
use crate::models::{App, Confirm};
use crate::ops::win_bottlenecks as op;

/// Processes a key event when `Overlay::WinBottlenecks` is active.
pub(super) fn process(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> bool {
    let Some((mode, field)) = op::current_state(app) else {
        return false;
    };
    let plain = modifiers.is_empty() || modifiers == KeyModifiers::SHIFT;
    match mode {
        BottleneckMode::List => process_list(app, field, code, plain),
        BottleneckMode::Confirm { .. } => process_confirm(app, code, plain),
        BottleneckMode::Queued(work) | BottleneckMode::Running(work) => {
            if work != BottleneckWork::Apply
                && (matches!(code, KeyCode::Esc | KeyCode::F(10))
                    || (plain && matches!(code, KeyCode::Char('c' | 'C'))))
            {
                op::cancel(app);
            }
        }
    }
    true
}

fn process_list(app: &mut App, field: BottleneckField, code: KeyCode, plain: bool) {
    match code {
        KeyCode::Esc | KeyCode::F(10) => op::cancel(app),
        KeyCode::F(5) => op::rescan(app),
        KeyCode::Char('r' | 'R') if plain => op::rescan(app),
        KeyCode::Char('a' | 'A') if plain => op::select_issues(app),
        KeyCode::Char('f' | 'F') if plain => op::request_fix(app),
        KeyCode::Char('c' | 'C') if plain => op::cancel(app),
        KeyCode::Char(' ') => op::space_checked(app),
        KeyCode::Down | KeyCode::Tab => op::move_focus(app, FocusDirection::Forward),
        KeyCode::Up | KeyCode::BackTab => op::move_focus(app, FocusDirection::Backward),
        KeyCode::Right if !matches!(field, BottleneckField::Item(_)) => {
            op::move_focus(app, FocusDirection::Forward);
        }
        KeyCode::Left if !matches!(field, BottleneckField::Item(_)) => {
            op::move_focus(app, FocusDirection::Backward);
        }
        KeyCode::Enter => activate_field(app, field),
        _ => {}
    }
}

fn activate_field(app: &mut App, field: BottleneckField) {
    match field {
        BottleneckField::Item(_) => op::toggle_and_advance(app),
        BottleneckField::SelectIssues => op::select_issues(app),
        BottleneckField::FixSelected => op::request_fix(app),
        BottleneckField::Rescan => op::rescan(app),
        BottleneckField::Close => op::cancel(app),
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
        KeyCode::Enter => op::confirm_fix(app),
        _ => {}
    }
}

#[cfg(test)]
mod tests;
