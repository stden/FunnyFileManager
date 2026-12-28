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

#[test]
fn measure_follows_symlinked_root_directory() {
    let dir = TempDir::new().expect("temp dir");
    let target = dir.path().join("real");
    let link = dir.path().join("root_link");
    fs::create_dir(&target).expect("real dir");
    fs::write(target.join("data.bin"), [7; 4096]).expect("data");
    std::os::unix::fs::symlink(&target, &link).expect("symlink");

    let (rows, unread) = measure(&link, &AtomicBool::new(false)).expect("measure symlink root");
    assert_eq!(unread, 0);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "data.bin");
}

#[cfg(target_os = "linux")]
#[test]
fn visit_pops_directory_when_read_errors() {
    let dir = TempDir::new().expect("temp dir");
    let opened =
        Dir::new(open(dir.path(), OFlags::PATH | OFlags::DIRECTORY, Mode::empty()).unwrap())
            .unwrap();
    let mut stack = vec![opened];
    let mut rows = Vec::new();
    assert!(visit(&mut stack, &mut rows, &mut |_, _| true).is_err());
    assert!(stack.is_empty());
}
