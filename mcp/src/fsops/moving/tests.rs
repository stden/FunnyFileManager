//! Purpose: The rename itself refuses to replace, so a destination that
//! appears after the check is not destroyed.

use super::*;

#[test]
fn a_destination_that_appeared_after_the_check_survives_the_rename() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let dest = root.path().join("dest");
    fs::write(&source, "mine").unwrap();
    fs::write(&dest, "theirs").unwrap();
    let error = rename_within(&source, &dest).expect_err("the rename replaced it");
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&dest).unwrap(), "theirs");
    assert!(source.exists());
}

#[test]
fn a_file_system_without_exclusive_rename_still_moves() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let dest = root.path().join("dest");
    fs::write(&source, "mine").unwrap();
    or_plain_rename(Err(rustix::io::Errno::NOTSUP), &source, &dest).unwrap();
    assert_eq!(fs::read_to_string(&dest).unwrap(), "mine");
}
