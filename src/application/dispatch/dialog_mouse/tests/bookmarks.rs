//! Folder shortcut buttons, rows and global actions use the displayed slot.

use super::*;
use crate::action::Action;
use crate::application::dispatch::actions::apply_panel_action;
use crate::models::{BookmarkSlot, Bookmarks};

#[test]
fn shortcuts_buttons_and_rows_select_the_displayed_slot() {
    let dir = TempDir::new().unwrap();
    let mut app = app_at(&dir);
    crate::ops::shortcuts::open(&mut app);
    for (index, key) in [
        KeyCode::Enter,
        KeyCode::Insert,
        KeyCode::Delete,
        KeyCode::Esc,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(code(&mut app, index), key);
    }
    assert!(click_dialog_row(&mut app, BookmarkSlot::COUNT).is_none());
    assert_eq!(click_dialog_row(&mut app, 4).unwrap().code, KeyCode::Enter);
    assert!(matches!(app.overlay, Overlay::FolderShortcuts(ref dialog) if dialog.cursor == 4));
}

#[test]
fn panel_actions_save_and_restore_the_active_directory() {
    let dir = TempDir::new().unwrap();
    let mut app = app_at(&dir);
    app.bookmarks = Bookmarks::default();
    let slot = BookmarkSlot::new(4).unwrap();
    let mut term = terminal();
    apply_panel_action(&mut term, &mut app, Action::BookmarkSet(slot));
    let subdir = dir.path().join("child");
    std::fs::create_dir(&subdir).unwrap();
    app.get_active_panel().navigate_to(subdir).unwrap();
    apply_panel_action(&mut term, &mut app, Action::BookmarkGo(slot));
    assert_eq!(app.get_active_panel_ref().path, dir.path());
}

#[test]
fn with_an_idle_search_backspace_keeps_the_remote_panel() {
    let dir = TempDir::new().unwrap();
    let mut app = crate::test_support::netbox::app_on_host(dir.path(), &[], None);
    crate::application::dispatch::navigation::shorten_quick_search(&mut app);
    assert!(matches!(
        app.get_active_panel_ref().kind,
        crate::models::PanelKind::Remote(_)
    ));
}
