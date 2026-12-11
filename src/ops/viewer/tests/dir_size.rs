//! Unit tests: bounded worker pool and cancellation for F3 directory sizing.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn measure_panel_with_cancel_stops_on_signal_and_sets_status() -> io::Result<()> {
    let temp = TempDir::new()?;
    for i in 0..4 {
        let dir = temp.path().join(format!("dir{i}"));
        fs::create_dir(&dir)?;
        fs::write(dir.join("f.bin"), [b'x'; 16])?;
    }
    let mut app = App::new()?;
    app.left_panel.path = temp.path().to_path_buf();
    app.left_panel.load_entries()?;
    let flag = AtomicBool::new(false);
    crate::ops::viewer::dir_size::measure_panel_with_cancel(&mut app, || {
        flag.swap(true, Ordering::Relaxed);
        true
    });
    assert!(matches!(
        &app.status,
        Status::CommandOutput(msg) if msg.contains("cancelled")
    ));
    Ok(())
}

#[test]
fn cancelling_a_single_directory_scan_reports_the_cancellation() -> io::Result<()> {
    let dir = TempDir::new()?;
    let mut app = App::new()?;
    super::super::dir_size::measure_one_with_cancel(&mut app, dir.path(), || true);
    assert!(matches!(app.status, Status::CommandOutput(ref msg) if msg.contains("cancelled")));
    Ok(())
}
