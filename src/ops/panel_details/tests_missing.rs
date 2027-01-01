//! Purpose: Check missing entries, changes since listing and Windows link identity.

use super::*;
use tempfile::TempDir;

#[test]
fn missing_entries_are_skipped_by_links_and_owners_details() -> io::Result<()> {
    let dir = TempDir::new()?;
    let missing = [DirEntry {
        name: "missing.txt".to_owned(),
        ..DirEntry::default()
    }];

    let links = details_for(dir.path(), &missing, PanelView::Links, &[])?;
    assert!(links.links.is_empty());

    #[cfg(unix)]
    {
        let owners = details_for(dir.path(), &missing, PanelView::Owners, &[])?;
        assert!(owners.owners.is_empty());
    }
    Ok(())
}

#[cfg(windows)]
#[test]
fn links_view_needs_no_extra_stat_for_regular_windows_files() -> io::Result<()> {
    let dir = TempDir::new()?;
    let first = dir.path().join("first");
    fs::write(&first, "x")?;
    fs::hard_link(&first, dir.path().join("second"))?;
    fs::write(dir.path().join("single"), "x")?;
    fs::write(dir.path().join("vanished"), "x")?;
    let panel = Panel::new(dir.path().to_owned())?;
    fs::remove_file(dir.path().join("vanished"))?;

    let mut queried = Vec::new();
    let column = collect_links(&panel.path, &panel.entries, |path| {
        queried.push(path.to_owned());
        fs::symlink_metadata(path)
    });

    assert_eq!(column.get("first").map(String::as_str), Some("2"));
    assert_eq!(column.get("second").map(String::as_str), Some("2"));
    assert_eq!(column.get("single").map(String::as_str), Some("1"));
    assert!(!column.contains_key("vanished"));
    assert!(!queried.contains(&first), "extra queries: {queried:?}");
    assert!(!queried.contains(&dir.path().join("second")));
    assert!(!queried.contains(&dir.path().join("single")));
    Ok(())
}

#[cfg(windows)]
#[test]
fn links_view_recognizes_a_windows_link_that_replaced_a_listed_file() -> io::Result<()> {
    let dir = TempDir::new()?;
    let path = dir.path().join("changed");
    let target = dir.path().join("target");
    fs::create_dir(&target)?;
    fs::write(&path, "x")?;
    let mut panel = Panel::new(dir.path().to_owned())?;
    fs::remove_file(&path)?;
    crate::test_support::make_dir_link(&target, &path)?;
    set_view(&mut panel, PanelView::Links)?;
    let text = panel.details.links.get("changed");
    assert!(text.is_some_and(|text| text.contains('→')));
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_file_symlink_shows_its_target_even_after_the_target_disappears() -> io::Result<()> {
    let dir = TempDir::new()?;
    let target = dir.path().join("target");
    let link = dir.path().join("link");
    fs::write(&target, "x")?;
    if let Err(error) = std::os::windows::fs::symlink_file("target", &link) {
        // Creating file symlinks requires Developer Mode or the symlink privilege.
        if error.raw_os_error() == Some(1314) {
            return Ok(());
        }
        return Err(error);
    }
    let stale = DirEntry {
        name: "link".to_owned(),
        ..DirEntry::default()
    };
    let read = || entry_links(dir.path(), &stale, &mut |path| fs::symlink_metadata(path));
    assert_eq!(windows::plain_file_links(&link), None);
    assert_eq!(read().as_deref(), Some("→ target"));
    fs::remove_file(target)?;
    assert_eq!(read().as_deref(), Some("→ target"));
    Ok(())
}

#[cfg(windows)]
#[test]
fn identical_contents_and_link_counts_do_not_imply_the_same_windows_file() -> io::Result<()> {
    let dir = TempDir::new()?;
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    let alias = dir.path().join("alias");
    fs::write(&first, "same")?;
    fs::write(&second, "same")?;
    fs::hard_link(&first, &alias)?;
    fs::hard_link(&second, dir.path().join("other-alias"))?;
    assert_eq!(windows::link_count(&first), "2");
    assert_eq!(windows::link_count(&second), "2");
    assert!(!windows::are_same_hard_link(&first, &second));

    fs::remove_file(alias)?;
    assert_eq!(windows::plain_file_links(&first).as_deref(), Some("1"));
    assert_eq!(windows::plain_file_links(&second).as_deref(), Some("2"));
    Ok(())
}
