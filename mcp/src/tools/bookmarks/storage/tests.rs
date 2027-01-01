//! Purpose: Bookmark storage never destroys what it could not read, and never
//! leaves half a file. Works on explicit paths only.

use super::*;

#[test]
fn a_damaged_bookmark_file_is_not_overwritten() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("bookmarks.json");
    fs::write(&path, "{\"work\": \"/srv\",").unwrap();
    let outcome = modify_bookmarks(&path, |map| {
        map.insert("new".into(), serde_json::json!("/tmp"));
        Ok(())
    });
    assert_eq!(fs::read_to_string(&path).unwrap(), "{\"work\": \"/srv\",");
    assert!(outcome.is_err());
}

#[test]
fn a_failed_first_write_leaves_no_partial_file() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("bookmarks.json");
    let outcome = create_bookmark_file(&path, |file| {
        io::Write::write_all(file, b"{\"wo")?;
        Err(io::Error::other("disk full"))
    });
    assert!(outcome.is_err());
    assert!(!path.exists(), "a truncated bookmarks file stayed behind");
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn an_unreadable_bookmark_file_is_not_treated_as_empty() {
    let root = tempfile::tempdir().unwrap();
    assert!(load_from(root.path()).is_err());
}
