//! Purpose: Keys for the Folder shortcuts dialog (`Commands -> Folder shortcuts`).

use crossterm::event::{KeyCode, KeyModifiers};

use crate::models::{App, BookmarkSlot, Overlay};
use crate::ops::shortcuts::{forget_slot, jump_slot, set_slot};

pub(super) fn process(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> bool {
    let Overlay::FolderShortcuts(dialog) = &mut app.overlay else {
        return false;
    };
    let slot = dialog.slot();
    match code {
        KeyCode::Esc | KeyCode::F(10) => app.close_overlay(),
        KeyCode::Up | KeyCode::BackTab => dialog.move_by(-1),
        KeyCode::Down | KeyCode::Tab => dialog.move_by(1),
        KeyCode::Home | KeyCode::PageUp => dialog.select(0),
        KeyCode::End | KeyCode::PageDown => dialog.select(BookmarkSlot::COUNT - 1),
        KeyCode::Insert | KeyCode::F(4) => set_slot(app, slot),
        KeyCode::Delete | KeyCode::F(8) => forget_slot(app, slot),
        KeyCode::Enter => jump_and_close(app, slot),
        KeyCode::Char(digit @ '0'..='9')
            if !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
            let target = slot_from_digit(digit);
            dialog.select(target.as_usize());
            jump_and_close(app, target);
        }
        _ => {}
    }
    true
}

fn jump_and_close(app: &mut App, slot: BookmarkSlot) {
    if jump_slot(app, slot) {
        app.close_overlay();
    }
}

fn slot_from_digit(digit: char) -> BookmarkSlot {
    let number = u8::try_from(u32::from(digit).saturating_sub(u32::from('0'))).unwrap_or(0);
    BookmarkSlot::new(number).unwrap_or_default()
}

#[cfg(test)]
mod tests;
