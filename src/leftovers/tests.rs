//! Purpose: Check the leftover command's arguments, its listing and its deletion. The
//! file-level checks live in the two modules beside this file.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use super::{arguments, parse, run_in, Mode, Options, FLAG};

mod find_and_remove;
mod sizes;

fn write_file(root: &Path, relative: &str, content: &str) -> PathBuf {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("path has a parent")).expect("create directories");
    fs::write(&path, content).expect("write file");
    path
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn options(mode: Mode, include_target: bool) -> Options {
    Options {
        mode,
        include_target,
    }
}

#[test]
fn the_flag_selects_the_command_and_keeps_its_arguments() {
    let args = os(&[FLAG, "--apply"]);

    assert_eq!(arguments(&args), Some(&args[1..]));
    assert_eq!(arguments(&os(&["--automation"])), None);
    assert_eq!(arguments(&[]), None);
}

#[test]
fn parse_defaults_to_a_dry_run_without_target() {
    assert_eq!(parse(&[]), Ok(options(Mode::DryRun, false)));
    assert_eq!(
        parse(&os(&["--apply", "--target"])),
        Ok(options(Mode::Apply, true))
    );
}

#[test]
fn parse_rejects_an_unknown_option_by_name() {
    let error = parse(&os(&["--nope"])).expect_err("unknown option");

    assert!(error.contains("--nope"), "{error}");
}

#[test]
fn a_dry_run_lists_leftovers_and_deletes_nothing() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let cache = write_file(root, "__pycache__/a.pyc", "x")
        .parent()
        .expect("dir")
        .to_path_buf();
    let mut out = Vec::<u8>::new();

    run_in(root, options(Mode::DryRun, false), &mut out).expect("run");

    let text = String::from_utf8(out).expect("utf8");
    assert!(cache.exists());
    assert!(text.contains("__pycache__"), "{text}");
    assert!(text.contains("Dry run: 1 paths"), "{text}");
}

#[test]
fn apply_deletes_the_leftovers_and_reports_them() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let cache = write_file(root, "__pycache__/a.pyc", "x")
        .parent()
        .expect("dir")
        .to_path_buf();
    let mut out = Vec::<u8>::new();

    run_in(root, options(Mode::Apply, false), &mut out).expect("run");

    let text = String::from_utf8(out).expect("utf8");
    assert!(!cache.exists());
    assert!(text.contains("Deleted 1 paths"), "{text}");
}

#[test]
fn target_is_only_touched_with_the_target_option() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let target_file = write_file(root, "target/debug/app", "x");

    run_in(root, options(Mode::DryRun, false), &mut Vec::<u8>::new()).expect("run");
    assert!(target_file.exists());

    run_in(root, options(Mode::Apply, true), &mut Vec::<u8>::new()).expect("run");
    assert!(!root.join("target").exists());
}
