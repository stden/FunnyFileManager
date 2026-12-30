//! Purpose: Replaced directories, special files and empty traversal state.

use super::*;
use std::fs;
use std::os::unix::net::UnixStream;
use tempfile::TempDir;

#[test]
fn space_analysis_rejects_a_directory_replaced_between_stat_and_open() {
    let dir = TempDir::new().expect("temp dir");
    let root = dir.path().join("tree");
    let entry = root.join("child");
    let replacement = dir.path().join("replacement");
    fs::create_dir_all(&entry).expect("child");
    fs::create_dir(&replacement).expect("replacement");
    fs::write(replacement.join("payload"), [1; 8192]).expect("file");

    let opened = Dir::new(open(&root, flags(), Mode::empty()).unwrap()).unwrap();
    let mut replaced = false;
    let (rows, unread) = walk(opened, &AtomicBool::new(false), |_, kind| {
        if kind == Shape::Folder && !replaced {
            fs::rename(&replacement, &entry).expect("replace");
            replaced = true;
        }
        true
    })
    .expect("walk");
    assert_eq!(unread, 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "child");
}

#[test]
fn space_analysis_special_files_and_empty_stacks_do_not_create_spurious_rows() {
    let (socket, _peer) = UnixStream::pair().expect("socket pair");
    let stat = rustix::fs::fstat(&socket).expect("socket metadata");
    assert_eq!(shape(&stat), Shape::Special);
    let mut rows = Vec::new();
    record(&mut rows, c"socket", &stat, Shape::Special, false);
    visit(&mut Vec::new(), &mut rows, &mut |_, _| true).expect("empty");
    assert_eq!(rows.len(), 0);
}
