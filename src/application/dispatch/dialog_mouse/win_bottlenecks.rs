//! Purpose: Mouse row and button mapping for the Windows Performance Bottlenecks overlay.

use crossterm::event::{KeyCode, KeyEvent};

use crate::models::win_bottlenecks::{BottleneckField, BottleneckMode};
use crate::models::WinBottlenecksDialog;

pub(super) fn button_key(dialog: &mut WinBottlenecksDialog, index: usize) -> KeyEvent {
    match dialog.mode {
        BottleneckMode::List => {
            dialog.field = match index {
                0 => BottleneckField::SelectIssues,
                1 => BottleneckField::FixSelected,
                2 => BottleneckField::Rescan,
                _ => BottleneckField::Close,
            };
            KeyCode::Enter.into()
        }
        BottleneckMode::Confirm { .. } => KeyCode::Char(if index == 0 { 'y' } else { 'n' }).into(),
        BottleneckMode::Queued(_) | BottleneckMode::Running(_) => KeyCode::Esc.into(),
    }
}

pub(super) fn click_row(dialog: &mut WinBottlenecksDialog, index: usize) {
    if !matches!(dialog.mode, BottleneckMode::List) {
        return;
    }
    if let Some((idx, item)) = index
        .checked_sub(4)
        .and_then(|idx| dialog.findings.get_mut(idx).map(|item| (idx, item)))
    {
        dialog.field = BottleneckField::Item(idx);
        item.toggle_checked();
    }
}

pub(super) fn click_win_opt_row(dialog: &mut crate::models::WinOptDialog, index: usize) {
    if !matches!(dialog.mode, crate::models::win_opt::WinOptMode::Checklist) {
        return;
    }
    if let Some((idx, item)) = index
        .checked_sub(3)
        .and_then(|idx| dialog.rows.get_mut(idx).map(|item| (idx, item)))
    {
        dialog.field = crate::models::win_opt::WinOptField::Item(idx);
        item.toggle_checked();
    }
}
