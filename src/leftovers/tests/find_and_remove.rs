//! Purpose: Check which paths the leftover scan finds, that `target/` is kept unless asked,
//! and that removing a symlink unlinks it instead of following it.

use std::path::PathBuf;

use super::write_file;
use crate::leftovers::scan::{find, remove};

#[test]
fn find_returns_caches_and_profiles_at_any_depth_sorted() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let pycache = write_file(root, "pkg/__pycache__/mod.pyc", "x")
        .parent()
        .expect("dir")
        .to_path_buf();
    let ruff = write_file(root, ".ruff_cache/CACHEDIR.TAG", "x")
        .parent()
        .expect("dir")
        .to_path_buf();
    let profile = write_file(root, "default_1_0_1.profraw", "x");
    write_file(root, "src/main.rs", "fn main() {}");

    let found = find(root, false).expect("scan");

    let mut expected = vec![ruff, pycache, profile];
    expected.sort();
    assert_eq!(found, expected);
}

#[test]
fn find_skips_git_and_target_unless_asked() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    write_file(root, ".git/__pycache__/x.pyc", "x");
    write_file(root, "target/debug/app", "x");

    assert_eq!(find(root, false).expect("scan"), Vec::<PathBuf>::new());
    assert_eq!(find(root, true).expect("scan"), vec![root.join("target")]);
}

#[test]
fn asking_for_target_without_one_finds_nothing_extra() {
    let temp = tempfile::tempdir().expect("tempdir");

    assert_eq!(
        find(temp.path(), true).expect("scan"),
        Vec::<PathBuf>::new()
    );
}

#[cfg(unix)]
#[test]
fn a_symlink_is_unlinked_and_what_it_points_to_survives() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let outside = write_file(root, "outside/keep.txt", "keep")
        .parent()
        .expect("dir")
        .to_path_buf();
    let link = root.join("__pycache__");
    std::os::unix::fs::symlink(&outside, &link).expect("symlink");

    assert_eq!(find(root, false).expect("scan"), vec![link.clone()]);
    remove(&link).expect("remove link");

    assert!(std::fs::symlink_metadata(&link).is_err());
    assert!(outside.join("keep.txt").exists());
}

#[test]
fn remove_deletes_a_directory_tree_and_a_file() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let tree = write_file(root, "__pycache__/a.pyc", "x")
        .parent()
        .expect("dir")
        .to_path_buf();
    let profile = write_file(root, "run.profraw", "x");

    remove(&tree).expect("remove tree");
    remove(&profile).expect("remove file");

    assert!(!tree.exists());
    assert!(!profile.exists());
}
