//! Background scans must never replace a newer dialog or its selection.
use super::*;
use crate::models::win_bottlenecks::{BottleneckSeverity, Elevation};
use crate::ops::win_bottlenecks::{cancel, open_with};
use std::sync::mpsc;

mod cleanup;

#[test]
fn rescan_never_forwards_selected_fixes_to_the_worker() {
    let mut app = App::new().unwrap();
    open_with(&mut app, vec![row("checked")], Elevation::Standard);
    queue(&mut app, Work::Rescan);
    let mut jobs = Jobs::default();
    assert!(jobs.pump_with(&mut app, |_, ids| {
        assert_eq!(ids, []);
        (vec![row("fresh")], None)
    }));
    wait(&jobs);
    assert!(jobs.collect(&mut app));
    let dialog = dialog_mut(&mut app).unwrap();
    assert_eq!(dialog.findings[0].detail, "fresh");
    assert!(dialog.findings[0].checked);
}

#[test]
fn closed_scanner_cannot_start_a_worker_or_restore_a_dismissed_overlay() {
    let mut app = App::new().unwrap();
    let mut jobs = Jobs::default();
    app.close_overlay();
    queue(&mut app, Work::Scan);
    assert!(!jobs.pump_with(&mut app, |_, _| panic!("dialog is closed")));
    assert!(jobs.pending.is_none());
    failed(&mut app, "diagnostics unavailable".to_owned());
    assert!(dialog_mut(&mut app).is_none());
    assert!(
        matches!(app.status, Status::Error(ref message) if message == "diagnostics unavailable")
    );
}

fn row(detail: &str) -> BottleneckFinding {
    BottleneckFinding {
        id: BottleneckId::MemoryPressure,
        severity: BottleneckSeverity::Warning,
        detail: detail.to_owned(),
        checked: false,
    }
}

fn wait(jobs: &Jobs) {
    let start = std::time::Instant::now();
    while !jobs.pending.as_ref().unwrap().is_finished() {
        assert!(start.elapsed().as_secs() < 5);
        thread::yield_now();
    }
}

#[test]
fn closed_scan_cannot_replace_a_new_request() {
    let mut app = App::new().unwrap();
    let mut jobs = Jobs::default();
    let (release, blocked) = mpsc::channel();
    open_with(&mut app, Vec::new(), Elevation::Standard);
    queue(&mut app, Work::Scan);
    assert!(jobs.pump_with(&mut app, move |_, _| {
        blocked.recv().unwrap();
        (vec![row("obsolete")], None)
    }));
    cancel(&mut app);
    open_with(&mut app, Vec::new(), Elevation::Standard);
    queue(&mut app, Work::Scan);
    assert!(!jobs.pump_with(&mut app, |_, _| panic!("overlapping scans")));
    release.send(()).unwrap();
    wait(&jobs);
    assert!(jobs.pump_with(&mut app, |_, _| (vec![row("new")], None)));
    assert_eq!(dialog_mut(&mut app).unwrap().findings, []);
    wait(&jobs);
    assert!(jobs.collect(&mut app));
    let dialog = dialog_mut(&mut app).unwrap();
    assert_eq!(dialog.findings[0].detail, "new");
    assert!(dialog.findings[0].checked);
}

#[test]
fn refresh_preserves_manual_selection_and_fix_status() {
    let mut app = App::new().unwrap();
    let mut jobs = Jobs::default();
    open_with(&mut app, vec![row("old")], Elevation::Standard);
    dialog_mut(&mut app).unwrap().toggle_focused();
    queue(&mut app, Work::Rescan);
    assert!(jobs.pump_with(&mut app, |work, _| {
        assert_eq!(work, Work::Rescan);
        (vec![row("refreshed")], None)
    }));
    wait(&jobs);
    assert!(jobs.collect(&mut app));
    let dialog = dialog_mut(&mut app).unwrap();
    assert_eq!(dialog.checked_ids(), []);
    dialog.toggle_focused();
    queue(&mut app, Work::Apply);
    assert!(jobs.pump_with(&mut app, |work, selected| {
        assert_eq!(work, Work::Apply);
        assert_eq!(selected, [BottleneckId::MemoryPressure]);
        (Vec::new(), Some("Fixed 1".to_owned()))
    }));
    wait(&jobs);
    assert!(jobs.collect(&mut app));
    assert_eq!(app.status_text(), "Fixed 1");
    assert_eq!(dialog_mut(&mut app).unwrap().mode, BottleneckMode::List);
}

#[test]
fn failed_diagnostic_spawn_can_be_retried_without_running_fixes() {
    let mut app = App::new().unwrap();
    open_with(&mut app, vec![row("checked")], Elevation::Standard);
    queue(&mut app, Work::Apply);
    let mut jobs = Jobs::default();
    let huge = thread::Builder::new().stack_size(1 << (usize::BITS - 2));
    assert!(jobs.pump_with_builder(&mut app, huge, |_, _| panic!("must not apply changes")));
    assert!(jobs.pending.is_none());
    assert!(app
        .status_text()
        .contains("Cannot start Windows diagnostics"));
    assert_eq!(dialog_mut(&mut app).unwrap().mode, BottleneckMode::List);
}

#[test]
fn failed_worker_leaves_a_retryable_dialog() {
    let mut app = App::new().unwrap();
    let mut jobs = Jobs::default();
    open_with(&mut app, Vec::new(), Elevation::Standard);
    queue(&mut app, Work::Scan);
    assert!(jobs.pump_with(&mut app, |_, _| panic!("test worker failure")));
    wait(&jobs);
    assert!(jobs.pump(&mut app));
    assert!(app.status_text().contains("worker stopped"));
    assert_eq!(dialog_mut(&mut app).unwrap().mode, BottleneckMode::List);
    assert!(!jobs.pump(&mut app));
}

#[test]
fn completed_scan_is_discarded_after_close() {
    let mut app = App::new().unwrap();
    let mut jobs = Jobs::default();
    open_with(&mut app, Vec::new(), Elevation::Standard);
    queue(&mut app, Work::Scan);
    assert!(jobs.pump_with(&mut app, |_, _| (vec![row("obsolete")], None)));
    cancel(&mut app);
    wait(&jobs);
    assert!(!jobs.pump(&mut app));
    assert!(jobs.pending.is_none());
    assert_eq!(app.status_text(), "Windows bottleneck scanner closed");
}
