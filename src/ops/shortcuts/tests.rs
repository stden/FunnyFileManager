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

#[test]
fn missing_bookmark_directory_leaves_the_panel_where_it_was() -> io::Result<()> {
    let root = TempDir::new()?;
    let mut app = App::with_panels(
        Panel::new(root.path().to_owned())?,
        Panel::new(root.path().to_owned())?,
    );
    let slot = BookmarkSlot::DEFAULT_ZERO;
    app.bookmarks.set(slot, root.path().join("deleted"));
    assert!(!jump_slot(&mut app, slot));
    assert!(matches!(
        app.status,
        Status::Bookmark(BookmarkStatus::OpenFailed { .. })
    ));
    assert_eq!(app.get_active_panel_ref().path, root.path());
    Ok(())
}

#[test]
fn a_blocked_store_preserves_session_changes() -> io::Result<()> {
    const CHILD: &str = "FFM_TEST_BLOCKED_BOOKMARKS";
    let dir = TempDir::new()?;
    if std::env::var_os(CHILD).is_some() {
        return update_blocked_store(dir.path());
    }
    let data = dir.path().join("not-a-directory");
    std::fs::write(&data, b"preserve")?;
    let status = std::process::Command::new(std::env::current_exe()?)
        .args(["--exact", std::thread::current().name().unwrap()])
        .env(CHILD, "1")
        .env("FFM_LOG", "1")
        .env("XDG_DATA_HOME", &data)
        .env("TMPDIR", dir.path())
        .env("TMP", dir.path())
        .env("TEMP", dir.path())
        .status()?;
    assert!(status.success());
    let errors = std::fs::read_to_string(dir.path().join("ffm_errors.log"))?;
    assert_eq!(errors.matches("saving bookmarks:").count(), 2);
    assert_eq!(std::fs::read(data)?, b"preserve");
    Ok(())
}

fn update_blocked_store(dir: &Path) -> io::Result<()> {
    let mut app = App::with_panels(Panel::new(dir.into())?, Panel::new(dir.into())?);
    app.bookmarks = crate::models::Bookmarks::load();
    let slot = BookmarkSlot::DEFAULT_ZERO;
    set_slot(&mut app, slot);
    assert_eq!(app.bookmarks.get(slot), Some(dir));
    forget_slot(&mut app, slot);
    assert!(app.bookmarks.get(slot).is_none());
    crate::diagnostics::run_with(|| Ok(())).unwrap();
    Ok(())
}
