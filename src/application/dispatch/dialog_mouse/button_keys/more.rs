//! Purpose: button-to-key mappings for the remaining modal overlays.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::plain;
use crate::models::{
    CleanupField, DiskCleanupDialog, Duplicates, DuplicatesField, FindFile, FindFileField,
    InputPrompt, Overlay, SessionEdit, SessionField,
};

pub(super) fn more_button_key(overlay: &mut Overlay, index: usize) -> Option<KeyEvent> {
    match overlay {
        Overlay::TempCleanup(dialog) => super::temp_cleanup::button(dialog, index),
        Overlay::Remote(dialog) => Some(super::remote_button_key(&mut dialog.0, index)),
        Overlay::FindFile(dialog) => Some(find_file_button_key(dialog, index)),
        Overlay::Duplicates(dialog) => Some(duplicates_button_key(dialog, index)),
        Overlay::SessionEdit(dialog) => Some(session_edit_button_key(dialog, index)),
        Overlay::DiskCleanup(dialog) => Some(disk_cleanup_button_key(dialog, index)),
        Overlay::WinBottlenecks(dialog) => {
            Some(super::super::win_bottlenecks::button_key(dialog, index))
        }
        Overlay::WinFoss(dialog) => Some(super::super::win_foss::button_key(dialog, index)),
        Overlay::Holiday(_) => Some(plain(match index {
            0 => KeyCode::Char(' '),
            1 => KeyCode::Tab,
            _ => KeyCode::Enter,
        })),
        Overlay::WinOpt(dialog) => Some(win_opt_button_key(dialog, index)),
        Overlay::InputPrompt(prompt) => Some(input_prompt_button_key(prompt, index)),
        Overlay::Question(_) => Some(plain(KeyCode::Char(if index == 0 { 'y' } else { 'n' }))),
        Overlay::Things(dialog) => Some(things_button_key(dialog, index)),
        Overlay::FolderShortcuts(_) => Some(plain(match index {
            0 => KeyCode::Enter,
            1 => KeyCode::Insert,
            2 => KeyCode::Delete,
            _ => KeyCode::Esc,
        })),
        _ => None,
    }
}

fn find_file_button_key(dialog: &mut FindFile, index: usize) -> KeyEvent {
    let target = if index == 0 {
        FindFileField::Find
    } else {
        FindFileField::Cancel
    };
    while dialog.field() != target {
        dialog.tab(true);
    }
    plain(KeyCode::Enter)
}

fn duplicates_button_key(dialog: &mut Duplicates, index: usize) -> KeyEvent {
    let field = if index == 0 {
        DuplicatesField::Start
    } else {
        DuplicatesField::Cancel
    };
    dialog.focus(field);
    plain(KeyCode::Enter)
}

fn session_edit_button_key(dialog: &mut SessionEdit, index: usize) -> KeyEvent {
    let target = if index == 0 {
        SessionField::Ok
    } else {
        SessionField::Cancel
    };
    while dialog.field() != target {
        dialog.tab(true);
    }
    plain(KeyCode::Enter)
}

fn disk_cleanup_button_key(dialog: &mut DiskCleanupDialog, index: usize) -> KeyEvent {
    dialog.field = if index == 0 {
        CleanupField::Run
    } else {
        CleanupField::Cancel
    };
    plain(KeyCode::Enter)
}

fn win_opt_button_key(dialog: &mut crate::models::WinOptDialog, index: usize) -> KeyEvent {
    use crate::models::win_opt::{WinOptField, WinOptMode};
    match dialog.mode {
        WinOptMode::Checklist => {
            dialog.field = match index {
                0 => WinOptField::SafePreset,
                1 => WinOptField::Apply,
                2 => WinOptField::Revert,
                _ => WinOptField::Cancel,
            };
            plain(KeyCode::Enter)
        }
        WinOptMode::Confirm { .. } => plain(KeyCode::Char(if index == 0 { 'y' } else { 'n' })),
    }
}

fn input_prompt_button_key(prompt: &mut InputPrompt, index: usize) -> KeyEvent {
    if prompt.on_cancel() != (index != 0) {
        prompt.toggle_button();
    }
    plain(KeyCode::Enter)
}

pub(super) fn archive_button_key(
    prompt: &mut crate::models::ArchivePrompt,
    index: usize,
) -> KeyEvent {
    prompt.field = if index == 0 {
        crate::models::ArchiveField::Add
    } else {
        crate::models::ArchiveField::Cancel
    };
    KeyEvent::new(KeyCode::Enter, KeyModifiers::empty())
}

pub(super) fn extract_button_key(
    prompt: &mut crate::models::ExtractPrompt,
    index: usize,
) -> KeyEvent {
    prompt.field = if index == 0 {
        crate::models::ExtractField::Extract
    } else {
        crate::models::ExtractField::Cancel
    };
    KeyEvent::new(KeyCode::Enter, KeyModifiers::empty())
}

/// Register / Cancel. A click on a dimmed Register does nothing: there is no
/// server to register.
pub(super) fn mcp_install_button_key(
    dialog: &mut crate::models::McpInstallDialog,
    index: usize,
) -> Option<KeyEvent> {
    dialog.field = match index {
        0 if dialog.can_register() => crate::models::McpInstallField::Register,
        0 => return None,
        _ => crate::models::McpInstallField::Cancel,
    };
    Some(plain(KeyCode::Enter))
}

pub(super) fn copy_button_key(
    prompt: &mut crate::copy::CopyPrompt,
    index: usize,
) -> Option<KeyEvent> {
    let code = match index {
        0 => {
            prompt.field = crate::copy::CopyField::Copy;
            KeyCode::Enter
        }
        2 => KeyCode::Esc,
        _ => return None,
    };
    Some(KeyEvent::new(code, KeyModifiers::empty()))
}

/// "Retry as administrator" is `A`; OK, the only button or the second, Esc.
pub(super) fn failed_button(failure: &crate::models::OperationFailed, index: usize) -> KeyCode {
    failed_button_key(failure.retry().is_some(), index)
}

pub(in crate::application::dispatch::dialog_mouse) const fn failed_button_key(
    has_retry: bool,
    index: usize,
) -> KeyCode {
    if has_retry && index == 0 {
        KeyCode::Char('a')
    } else {
        KeyCode::Esc
    }
}

fn things_button_key(dialog: &crate::models::things::ThingsDialog, index: usize) -> KeyEvent {
    let confirm = matches!(
        dialog.state,
        crate::models::things::ThingsState::ConfirmPatch { .. }
    );
    if confirm && index == 0 {
        plain(KeyCode::Enter)
    } else {
        plain(KeyCode::Esc)
    }
}
