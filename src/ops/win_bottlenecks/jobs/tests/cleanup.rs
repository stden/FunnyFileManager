//! Exercise the live worker only on a private temporary directory in a child process.

use super::*;
use crate::models::Confirm;
use crate::ops::win_bottlenecks::{answer_confirm, request_fix};
use std::{fs, io, path::Path, time::Duration};

const CHILD: &str = "FFM_TEST_ISOLATED_DIAGNOSTICS";

#[test]
fn confirmed_cleanup_is_followed_by_a_fresh_report() -> io::Result<()> {
    if let Some(directory) = std::env::var_os(CHILD) {
        return run_child(Path::new(&directory));
    }
    let temp = tempfile::Builder::new()
        .prefix("ffm-scan-fixture-")
        .tempdir()?;
    let old = temp.path().join("old.tmp");
    let file = fs::File::create(&old)?;
    let stale = std::time::SystemTime::now() - Duration::from_hours(48);
    file.set_times(fs::FileTimes::new().set_modified(stale))?;
    drop(file);
    fs::write(temp.path().join("fresh.tmp"), "keep")?;
    let status = std::process::Command::new(std::env::current_exe()?)
        .args(["--exact", thread::current().name().unwrap()])
        .env(CHILD, temp.path())
        .env("TEMP", temp.path())
        .env("TMP", temp.path())
        .status()?;
    assert!(status.success());
    assert!(!old.exists());
    assert_eq!(fs::read(temp.path().join("fresh.tmp"))?, b"keep");
    Ok(())
}

fn run_child(directory: &Path) -> io::Result<()> {
    let root = directory.canonicalize()?;
    assert_eq!(std::env::temp_dir().canonicalize()?, root);
    assert!(root
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("ffm-scan-fixture-"));
    assert!(root.join("old.tmp").is_file());
    assert_eq!(fs::read(root.join("fresh.tmp"))?, b"keep");
    let mut app = App::new()?;
    let mut jobs = Jobs::default();
    let mut item = row("fixture");
    item.id = BottleneckId::LowDiskAndTemp;
    open_with(&mut app, vec![item], Elevation::Standard);
    request_fix(&mut app);
    answer_confirm(&mut app, Confirm::Yes);
    assert!(jobs.pump(&mut app));
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while !jobs.pump(&mut app) {
        assert!(std::time::Instant::now() < deadline);
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(app.status_text(), "Fixed 1 bottleneck(s)");
    let dialog = dialog_mut(&mut app).unwrap();
    assert_eq!(dialog.mode, BottleneckMode::List);
    assert_eq!(dialog.findings.len(), BottleneckId::ALL.len());
    Ok(())
}
