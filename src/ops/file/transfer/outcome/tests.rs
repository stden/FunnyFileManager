//! Purpose: `BatchOutcome` keeps the first refusal and records subsequent errors.

use std::{io, path::Path};

use super::BatchOutcome;

#[test]
fn recording_a_second_error_preserves_the_first_denial() {
    let mut outcome = BatchOutcome::default();
    let first = Path::new("first.txt");
    let second = Path::new("second.txt");

    outcome.record(
        first,
        Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied")),
    );
    let initial_denial = outcome.denial.clone();
    outcome.record(second, Err(io::Error::other("later failure")));

    assert!(outcome.stopped());
    assert_eq!(outcome.errors.len(), 2);
    assert_eq!(outcome.denial, initial_denial);
}

#[test]
fn cancellation_reports_the_entries_already_completed() {
    use std::sync::{atomic::AtomicBool, Arc};

    let mut outcome = BatchOutcome::default();
    let source = Path::new("source.txt");
    outcome.record(source, Ok("destination.txt".into()));
    let _cancelled = crate::progress::transfer_scope(Some(Arc::new(AtomicBool::new(true))));

    outcome.record(
        source,
        crate::progress::transfer_checkpoint().map(|()| "destination.txt".into()),
    );

    assert!(outcome.stopped());
    assert_eq!(
        outcome.status(super::Purpose::Move, 0, 0).to_string(),
        "Rename/Move cancelled (1 completed)"
    );
}

#[test]
fn cancellation_before_the_first_entry_reports_nothing_completed() {
    use std::sync::{atomic::AtomicBool, Arc};

    let mut outcome = BatchOutcome::default();
    let _cancelled = crate::progress::transfer_scope(Some(Arc::new(AtomicBool::new(true))));

    outcome.record(
        Path::new("source.txt"),
        crate::progress::transfer_checkpoint().map(|()| "destination.txt".into()),
    );

    assert!(outcome.stopped());
    assert_eq!(
        outcome.status(super::Purpose::Move, 0, 0).to_string(),
        "Rename/Move cancelled"
    );
}
