//! Purpose: Mouse row and button mapping for the Windows open-source alternatives overlay.

use crossterm::event::{KeyCode, KeyEvent};

use crate::models::win_foss::WinFossMode;
use crate::models::WinFossDialog;

const LIST_START_ROW: usize = 3;

pub(super) fn button_key(dialog: &WinFossDialog, index: usize) -> KeyEvent {
    match dialog.mode {
        WinFossMode::List => KeyEvent::from(match index {
            0 => KeyCode::Enter,
            1 => KeyCode::Tab,
            2 => KeyCode::Char('i'),
            3 => KeyCode::Char('e'),
            _ => KeyCode::Esc,
        }),
        WinFossMode::Detail => {
            if dialog.selected_install_target().is_some() && index == 0 {
                KeyCode::Char('i').into()
            } else {
                KeyCode::Esc.into()
            }
        }
        WinFossMode::ConfirmInstall { .. } => {
            KeyCode::Char(if index == 0 { 'y' } else { 'n' }).into()
        }
    }
}

pub(super) fn click_row(dialog: &mut WinFossDialog, index: usize) -> Option<KeyEvent> {
    if !matches!(dialog.mode, WinFossMode::List) {
        return None;
    }
    let window = dialog.visible_window();
    let offset = index.checked_sub(LIST_START_ROW)?;
    let visible_index = window.start.checked_add(offset)?;
    if visible_index >= window.end {
        return None;
    }
    if dialog.cursor.index() == visible_index {
        return Some(KeyCode::Enter.into());
    }
    dialog.select_visible(visible_index);
    None
}
