//! Purpose: Folder shortcuts: opening the slot dialog and setting, jumping to,
//! or clearing the ten numbered bookmarks.

use std::io;
use std::path::Path;

use crate::models::{App, BookmarkSlot, Overlay, ShortcutList};
use crate::status::{BookmarkStatus, Status};

/// Opens the Folder shortcuts dialog (`Commands -> Folder shortcuts`).
pub fn open(app: &mut App) {
    app.set_overlay(Overlay::FolderShortcuts(ShortcutList::default()));
}

/// Saves the active panel directory into `slot` and updates the status line.
pub fn set_slot(app: &mut App, slot: BookmarkSlot) {
    let path = app.get_active_panel().path.clone();
    app.set_status(Status::Bookmark(BookmarkStatus::Set {
        slot,
        path: path.clone(),
    }));
    if let Err(error) = app.bookmarks.remember(slot, path) {
        crate::diagnostics::log_error(&format!("saving bookmarks: {error}"));
    }
}

/// Jumps the active panel to `slot`, returning `true` when navigation succeeded.
pub fn jump_slot(app: &mut App, slot: BookmarkSlot) -> bool {
    let Some(path) = app.bookmarks.get(slot).map(Path::to_path_buf) else {
        app.set_status(Status::Bookmark(BookmarkStatus::Empty { slot }));
        return false;
    };
    match app.get_active_panel().navigate_to(path) {
        Ok(()) => {
            let path = app.get_active_panel().path.clone();
            app.set_status(Status::Bookmark(BookmarkStatus::Opened { slot, path }));
            true
        }
        Err(error) => {
            app.set_status(Status::Bookmark(BookmarkStatus::OpenFailed {
                slot,
                error: error.to_string(),
            }));
            false
        }
    }
}

/// Clears `slot`, persists the change, and updates the status line.
pub fn forget_slot(app: &mut App, slot: BookmarkSlot) {
    if let Err(error) = app.bookmarks.forget(slot) {
        crate::diagnostics::log_error(&format!("saving bookmarks: {error}"));
    }
    app.set_status(Status::Bookmark(BookmarkStatus::Empty { slot }));
}

/// Navigates `:bookmark go <slot>` returning `Err(NotFound)` when empty.
pub(super) fn command_jump(app: &mut App, slot: BookmarkSlot) -> io::Result<()> {
    let Some(path) = app.bookmarks.get(slot).map(Path::to_path_buf) else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("bookmark {slot} is empty"),
        ));
    };
    app.get_active_panel().navigate_to(path)?;
    let path = app.get_active_panel().path.clone();
    app.set_status(Status::Bookmark(BookmarkStatus::Opened { slot, path }));
    Ok(())
}

#[cfg(test)]
mod tests;
