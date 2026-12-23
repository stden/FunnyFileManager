use crossterm::event::KeyCode;
use tempfile::TempDir;

use crate::models::{App, BookmarkSlot, Overlay, Panel};
use crate::popup::process_popup_input;
use crate::popup::tests::key;

#[test]
fn open_sets_the_variant_and_esc_closes_it() {
    let mut app = App::new().expect("test setup");
    crate::ops::shortcuts::open(&mut app);
    assert!(matches!(app.overlay, Overlay::FolderShortcuts(_)));

    process_popup_input(&mut app, key(KeyCode::Char('x')));
    assert!(
        matches!(app.overlay, Overlay::FolderShortcuts(_)),
        "other keys are consumed"
    );

    process_popup_input(&mut app, key(KeyCode::Esc));
    assert!(!app.overlay.is_active());
}

#[test]
fn shortcuts_dialog_navigates_sets_jumps_and_forgets_slots() {
    let dir_a = TempDir::new().expect("dir_a");
    let dir_b = TempDir::new().expect("dir_b");
    let left = Panel::new(dir_a.path().to_owned()).expect("left");
    let right = Panel::new(dir_b.path().to_owned()).expect("right");
    let mut app = App::from_panels(left, right);

    crate::ops::shortcuts::open(&mut app);
    process_popup_input(&mut app, key(KeyCode::Down));
    process_popup_input(&mut app, key(KeyCode::Insert));
    assert!(matches!(app.overlay, Overlay::FolderShortcuts(_)));
    let slot_1 = BookmarkSlot::new(1).expect("slot 1");
    assert_eq!(app.bookmarks.get(slot_1), Some(dir_a.path()));

    app.get_active_panel()
        .navigate_to(dir_b.path().to_owned())
        .expect("cd b");
    process_popup_input(&mut app, key(KeyCode::Char('1')));
    assert!(!app.overlay.is_active());
    assert_eq!(app.get_active_panel().path, dir_a.path());

    crate::ops::shortcuts::open(&mut app);
    process_popup_input(&mut app, key(KeyCode::Down));
    process_popup_input(&mut app, key(KeyCode::Delete));
    assert!(app.bookmarks.get(slot_1).is_none());
    process_popup_input(&mut app, key(KeyCode::Enter));
    assert!(matches!(app.overlay, Overlay::FolderShortcuts(_)));
}

#[test]
fn navigation_keys_move_to_both_ends_and_back_up_one_slot() {
    let mut app = App::new().expect("app");
    assert!(!super::process(
        &mut app,
        KeyCode::Home,
        crossterm::event::KeyModifiers::NONE
    ));
    crate::ops::shortcuts::open(&mut app);
    for (keycode, index) in [(KeyCode::End, 9), (KeyCode::Up, 8), (KeyCode::Home, 0)] {
        process_popup_input(&mut app, key(keycode));
        assert!(
            matches!(app.overlay, Overlay::FolderShortcuts(ref dialog) if dialog.cursor == index)
        );
    }
}
