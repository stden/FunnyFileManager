//! Purpose: A new file whose content could not be written does not stay behind.

use super::super::{write_new, write_new_with};
use std::io::{self, Write};

#[test]
fn a_failed_write_leaves_no_partial_new_file() {
    let dir = tempfile::TempDir::new().expect("temp dir");
    let path = dir.path().join("new.txt");

    let error = write_new_with(&path, |file| {
        file.write_all(b"partial")?;
        Err(io::ErrorKind::StorageFull.into())
    })
    .expect_err("the write fails");

    assert_eq!(error.kind(), io::ErrorKind::StorageFull);
    assert!(!path.exists(), "a truncated file was left behind");
}

#[test]
fn a_name_already_taken_keeps_its_file() {
    let dir = tempfile::TempDir::new().expect("temp dir");
    let path = dir.path().join("old.txt");
    write_new(&path, "old").expect("first");

    let error = write_new(&path, "new").expect_err("the name is taken");

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(std::fs::read_to_string(&path).expect("read"), "old");
}
