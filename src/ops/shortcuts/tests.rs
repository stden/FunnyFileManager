//! Unit tests for folder shortcuts slot operations (`set_slot`, `jump_slot`, `forget_slot`).

use super::*;
use crate::models::Panel;
use crate::test_support::EnvVarGuard;
use tempfile::TempDir;

#[test]
fn set_jump_and_forget_slot_update_bookmarks_and_panel() -> io::Result<()> {
    let xdg = TempDir::new()?;
    let _guard = EnvVarGuard::set("XDG_DATA_HOME", xdg.path());
    let first = TempDir::new()?;
    let second = TempDir::new()?;
    let mut app = App::with_panels(
        Panel::new(first.path().to_path_buf())?,
        Panel::new(second.path().to_path_buf())?,
    );
    let slot = BookmarkSlot::new(1).expect("slot 1");
    set_slot(&mut app, slot);
    assert!(app
        .get_active_panel()
        .navigate_to(second.path().to_path_buf())
        .is_ok());
    assert!(jump_slot(&mut app, slot));
    assert_eq!(app.get_active_panel_ref().path, first.path());
    forget_slot(&mut app, slot);
    assert!(!jump_slot(&mut app, slot));
    open(&mut app);
    assert!(matches!(app.overlay, Overlay::FolderShortcuts(_)));
    Ok(())
}
