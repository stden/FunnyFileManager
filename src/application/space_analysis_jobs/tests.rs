//! Purpose: Full scans finish on the event loop, and stale scans never replace a new dialog.

use super::*;
use crate::models::Panel;
use std::fs;
use std::time::{Duration, Instant};
use tempfile::TempDir;

fn queued(dir: &TempDir) -> App {
    let panel = Panel::new(dir.path().to_path_buf()).expect("panel");
    let mut app = App::with_panels(panel.clone(), panel);
    crate::ops::space_analysis::open(&mut app).expect("dialog");
    let Overlay::SpaceAnalysis(dialog) = &mut app.overlay else {
        panic!("dialog")
    };
    dialog.scan = Scan::Queued;
    app
}

fn finish(jobs: &mut SpaceJobs, app: &mut App) {
    let start = Instant::now();
    while jobs.pending.is_some() {
        jobs.pump(app);
        assert!(start.elapsed() < Duration::from_secs(5), "worker timed out");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn the_worker_replaces_the_preview_and_reports_errors() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("entry"), b"hello").expect("data");
    let mut app = queued(&dir);
    let mut jobs = SpaceJobs::default();
    assert_eq!(jobs.pump(&mut app), Redraw::Needed);
    finish(&mut jobs, &mut app);
    let Overlay::SpaceAnalysis(dialog) = &mut app.overlay else {
        panic!("dialog")
    };
    assert_eq!(dialog.scan, Scan::Allocated);
    assert_eq!(dialog.selected_name(), Some("entry"));

    dialog.scan = Scan::Queued;
    dir.close().expect("remove fixture");
    assert_eq!(jobs.pump(&mut app), Redraw::Needed);
    finish(&mut jobs, &mut app);
    let Overlay::SpaceAnalysis(dialog) = &app.overlay else {
        panic!("dialog")
    };
    assert!(matches!(dialog.scan, Scan::Failed(_)));
}

#[test]
fn closing_the_dialog_signals_the_worker_and_discards_late_replies() {
    let dir = TempDir::new().expect("temp dir");
    let mut app = queued(&dir);
    let mut jobs = SpaceJobs::default();
    jobs.pump(&mut app);
    let cancel = Arc::clone(&jobs.pending.as_ref().expect("started").cancel);
    app.close_overlay();
    assert_eq!(jobs.pump(&mut app), Redraw::Unchanged);
    assert!(cancel.load(Ordering::Relaxed));
    assert!(jobs.pending.is_none());
    assert!(!app.overlay.is_active());
}

#[test]
fn failed_launch_and_disconnected_worker_both_leave_an_idle_dialog() {
    let dir = TempDir::new().expect("temp dir");
    let mut app = queued(&dir);
    let mut jobs = SpaceJobs::default();
    let Overlay::SpaceAnalysis(dialog) = &mut app.overlay else {
        panic!("dialog")
    };
    let failed = |_| Err(io::Error::other("no threads available"));
    assert_eq!(jobs.launch(dialog, failed), Redraw::Needed);
    assert_eq!(dialog.scan, Scan::Failed("no threads available".to_owned()));
    assert!(jobs.pending.is_none());

    let (sender, receiver) = mpsc::channel();
    drop(sender);
    dialog.scan = Scan::Running;
    jobs.pending = Some(Pending {
        cancel: Arc::default(),
        receiver,
    });
    assert_eq!(jobs.pump(&mut app), Redraw::Needed);
    let Overlay::SpaceAnalysis(dialog) = &app.overlay else {
        panic!("dialog")
    };
    assert_eq!(dialog.scan, Scan::Failed("Scan worker stopped".to_owned()));
    assert_eq!(jobs.pump(&mut app), Redraw::Unchanged);
    assert!(jobs.pending.is_none());
}
