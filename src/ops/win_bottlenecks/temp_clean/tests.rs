//! Purpose: Handle races between scanning temporary entries and removing them.
use super::*;

#[test]
fn vanished_entries_and_type_changes_reclaim_nothing() {
    let root = tempfile::tempdir().unwrap();
    let entry = root.path().join("entry");
    assert_eq!(remove_entry(&entry, true), 0);
    assert_eq!(remove_entry(&entry, false), 0);
    fs::create_dir(&entry).unwrap();
    assert_eq!(remove_entry(&entry, false), 0);
    assert!(entry.is_dir());
}
