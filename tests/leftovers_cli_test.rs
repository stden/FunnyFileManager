//! Purpose: Run `ffm --cleanup-leftovers` as a process, the way a user runs it from a shell.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn ffm_in(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ffm"))
        .args(args)
        .current_dir(directory)
        .output()
        .expect("run ffm")
}

fn cache_with_one_file(root: &Path) -> std::path::PathBuf {
    let cache = root.join("__pycache__");
    fs::create_dir(&cache).expect("create cache");
    fs::write(cache.join("a.pyc"), "x").expect("write file");
    cache
}

#[test]
fn a_plain_run_lists_the_current_directory_and_deletes_nothing() {
    let temp = tempfile::tempdir().expect("tempdir");
    let cache = cache_with_one_file(temp.path());

    let output = ffm_in(temp.path(), &["--cleanup-leftovers"]);

    assert!(output.status.success());
    assert!(cache.exists());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("__pycache__"), "{stdout}");
    assert!(stdout.contains("Dry run: 1 paths"), "{stdout}");
}

#[test]
fn apply_deletes_the_leftovers() {
    let temp = tempfile::tempdir().expect("tempdir");
    let cache = cache_with_one_file(temp.path());

    let output = ffm_in(temp.path(), &["--cleanup-leftovers", "--apply"]);

    assert!(output.status.success());
    assert!(!cache.exists());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Deleted 1 paths"));
}

#[test]
fn an_unknown_option_exits_with_status_two_and_names_it() {
    let temp = tempfile::tempdir().expect("tempdir");

    let output = ffm_in(temp.path(), &["--cleanup-leftovers", "--bogus"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--bogus"));
}
