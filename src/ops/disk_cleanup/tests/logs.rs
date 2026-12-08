//! Purpose: The FFM logs row trims the two diagnostic logs and leaves every
//! other file in the folder alone.

use std::fs;

use tempfile::TempDir;

use crate::models::{CandidateState, CleanupCandidate, CleanupKind};
use crate::test_support::disk_cleanup::{app, dialog, run};

fn oversized() -> Vec<u8> {
    let mut body = b"DROP-THIS-PREFIX\n".to_vec();
    // The same 64 KiB tail `diagnostics` keeps. A shorter pad would leave the
    // dropped prefix inside that tail.
    body.extend(std::iter::repeat(b'y').take(64 * 1024));
    body.extend_from_slice(b"\nKEEP-ME\n");
    body
}

#[test]
fn trimming_ffm_logs_keeps_the_newest_line_and_reports_the_freed_size() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("ffm_actions.log"), oversized()).expect("actions");
    fs::write(dir.path().join("ffm_errors.log"), b"short\n").expect("errors");
    fs::write(dir.path().join("notes.txt"), b"keep").expect("notes");
    let mut dialog = dialog(vec![CleanupCandidate {
        label: "FFM logs",
        path: dir.path().to_path_buf(),
        kind: CleanupKind::Logs,
        state: CandidateState::Absent,
    }]);

    super::super::measure(&mut dialog, dir.path());

    let shown = dialog.candidates[0].size().expect("reclaimable size");
    assert!(dialog.candidates[0].is_checked());
    let mut app = app(dir.path(), dialog.candidates);
    run(&mut app);

    assert_eq!(
        fs::read(dir.path().join("ffm_actions.log")).expect("actions"),
        b"KEEP-ME\n"
    );
    assert_eq!(
        fs::read(dir.path().join("ffm_errors.log")).expect("errors"),
        b"short\n"
    );
    assert_eq!(
        fs::read(dir.path().join("notes.txt")).expect("notes"),
        b"keep"
    );
    assert_eq!(app.status.to_string(), format!("Freed {shown}"));
}
