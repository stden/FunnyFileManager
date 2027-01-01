//! Purpose: Trimming keeps the newest complete log lines and refuses anything
//! that is not a single regular file we own.

use std::fs;

use tempfile::TempDir;

use super::{compact_logs, reclaimable, ACTION_LOG, ERROR_LOG, TAIL_BYTES};

fn tail_len() -> usize {
    usize::try_from(TAIL_BYTES).expect("64 KiB fits")
}

fn byte_len(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).expect("length")
}

fn oversized() -> Vec<u8> {
    let mut body = b"DROP-THIS-PREFIX\n".to_vec();
    body.extend(std::iter::repeat_n(b'y', tail_len()));
    body.extend_from_slice(b"\nKEEP-ME\n");
    body
}

#[test]
fn an_oversized_log_keeps_the_newest_complete_line_and_leaves_other_files() {
    let dir = TempDir::new().expect("temp dir");
    let actions = dir.path().join(ACTION_LOG);
    let before = oversized();
    fs::write(&actions, &before).expect("actions log");
    fs::write(dir.path().join(ERROR_LOG), b"short\n").expect("errors log");
    fs::write(dir.path().join("notes.txt"), b"keep").expect("other file");

    let freed = compact_logs(dir.path()).expect("trim");

    assert_eq!(fs::read(&actions).expect("read"), b"KEEP-ME\n");
    assert_eq!(freed, byte_len(&before) - 8);
    assert_eq!(
        fs::read(dir.path().join(ERROR_LOG)).expect("errors"),
        b"short\n"
    );
    assert_eq!(
        fs::read(dir.path().join("notes.txt")).expect("notes"),
        b"keep"
    );
}

#[test]
fn a_log_without_a_line_break_keeps_its_raw_tail() {
    let dir = TempDir::new().expect("temp dir");
    let mut body = b"HEAD".to_vec();
    body.extend(std::iter::repeat_n(b'z', tail_len()));
    fs::write(dir.path().join(ACTION_LOG), &body).expect("log");

    let freed = compact_logs(dir.path()).expect("trim");

    let got = fs::read(dir.path().join(ACTION_LOG)).expect("read");
    assert_eq!(got, body[body.len() - tail_len()..]);
    assert_eq!(freed, byte_len(&body) - TAIL_BYTES);
}

#[test]
fn a_short_log_is_unchanged() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join(ERROR_LOG), b"short\n").expect("errors log");

    assert_eq!(compact_logs(dir.path()).expect("trim"), 0);
    assert_eq!(
        fs::read(dir.path().join(ERROR_LOG)).expect("read"),
        b"short\n"
    );
}

#[test]
fn a_directory_with_a_log_name_is_not_removed() {
    let dir = TempDir::new().expect("temp dir");
    fs::create_dir(dir.path().join(ACTION_LOG)).expect("directory");

    assert_eq!(compact_logs(dir.path()).expect("trim"), 0);
    assert!(dir.path().join(ACTION_LOG).is_dir());
}

#[cfg(unix)]
#[test]
fn a_symlink_and_a_second_hard_link_are_left_untouched() {
    let dir = TempDir::new().expect("temp dir");
    let target = dir.path().join("real.log");
    let body = oversized();
    fs::write(&target, &body).expect("target");
    std::os::unix::fs::symlink(&target, dir.path().join(ACTION_LOG)).expect("symlink");
    fs::write(dir.path().join("linked.log"), &body).expect("linked");
    fs::hard_link(dir.path().join("linked.log"), dir.path().join(ERROR_LOG)).expect("hard link");

    assert_eq!(compact_logs(dir.path()).expect("trim"), 0);
    assert_eq!(fs::read(&target).expect("target"), body);
    assert!(dir
        .path()
        .join(ACTION_LOG)
        .symlink_metadata()
        .expect("link")
        .file_type()
        .is_symlink());
    assert_eq!(
        fs::read(dir.path().join("linked.log")).expect("linked"),
        body
    );
}

#[test]
fn reclaimable_reports_what_trimming_would_free() {
    let dir = TempDir::new().expect("temp dir");
    let before = oversized();
    fs::write(dir.path().join(ACTION_LOG), &before).expect("actions log");

    assert_eq!(
        reclaimable(dir.path()).expect("size"),
        Some(byte_len(&before) - 8)
    );
    assert_eq!(
        fs::read(dir.path().join(ACTION_LOG)).expect("actions log"),
        before
    );
}

#[test]
fn reclaimable_is_none_when_nothing_would_be_freed() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join(ERROR_LOG), b"short\n").expect("errors log");

    assert_eq!(reclaimable(dir.path()).expect("size"), None);
}

#[test]
fn log_path_errors_leave_the_original_bytes_alone() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(ACTION_LOG);
    fs::write(&path, "original").unwrap();
    assert!(reclaimable(&dir.path().join("invalid\0path")).is_err());
    assert!(super::write_tail(&path, 4, b"tail").is_err());
    assert_eq!(fs::read(path).unwrap(), b"original");
    #[cfg(unix)]
    assert_eq!(
        super::open_read(dir.path()).unwrap_err().kind(),
        std::io::ErrorKind::InvalidInput
    );
}

#[test]
fn shrink_and_reclaimable_propagate_invalid_path_errors() {
    let dir = TempDir::new().unwrap();
    let bad = dir.path().join("bad\0name");
    assert!(super::shrink_file(&bad).is_err());
    assert!(super::excess_of(&bad).is_err());
    assert!(super::read_tail(dir.path(), TAIL_BYTES + 8).is_err());
    assert!(super::write_tail(dir.path(), 0, b"x").is_err());
    assert!(super::open_no_follow(&bad, false).is_err());
    let log = dir.path().join(ACTION_LOG);
    fs::write(&log, b"short").unwrap();
    assert!(super::read_tail(&log, TAIL_BYTES + 64).is_err());
}
