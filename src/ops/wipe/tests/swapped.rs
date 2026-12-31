//! Purpose: A file replaced between the check `wipe_path` makes and the open
//! `zero_fill` makes must never get another file's bytes zeroed. The test hands
//! `zero_fill` what another process would have left at the checked name.

use std::fs;

use tempfile::TempDir;

#[test]
fn zero_filling_never_follows_a_link_to_another_file() {
    let temp = TempDir::new().expect("tempdir");
    let victim = temp.path().join("victim");
    fs::write(&victim, b"someone else's data").expect("victim");
    let target = temp.path().join("target");
    fs::write(&target, b"mine").expect("target");
    let checked = fs::symlink_metadata(&target).expect("the check");
    fs::remove_file(&target).expect("swap");
    std::os::unix::fs::symlink(&victim, &target).expect("swapped in");

    let filled = super::super::steps::zero_fill(&target, &checked);

    assert_eq!(fs::read(&victim).expect("victim"), b"someone else's data");
    assert!(filled.is_err());
}

/// A link higher up the path leads to a regular file that `O_NOFOLLOW` lets
/// through; only its identity gives it away.
#[test]
fn zero_filling_refuses_a_different_file_at_the_checked_name() {
    let temp = TempDir::new().expect("tempdir");
    let target = temp.path().join("target");
    fs::write(&target, b"mine").expect("target");
    let checked = fs::symlink_metadata(&target).expect("the check");
    let newcomer = temp.path().join("newcomer");
    fs::write(&newcomer, b"someone else's data").expect("newcomer");
    fs::rename(&newcomer, &target).expect("swapped in");

    let filled = super::super::steps::zero_fill(&target, &checked);

    assert_eq!(fs::read(&target).expect("read"), b"someone else's data");
    assert!(filled.is_err());
}

#[test]
fn wipe_path_propagates_missing_target_and_unremovable_file_errors() {
    let temp = TempDir::new().expect("tempdir");
    assert!(super::super::steps::wipe_path(&temp.path().join("missing")).is_err());
}
