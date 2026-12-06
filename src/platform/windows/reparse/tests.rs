//! Unit tests for `is_runnable_executable` Win32 reparse-point check.

use super::*;
use std::io;
use tempfile::TempDir;

#[test]
fn is_runnable_executable_checks_regular_files_and_rejects_missing_or_dirs() -> io::Result<()> {
    let temp = TempDir::new()?;
    let file = temp.path().join("tool.exe");
    fs::write(&file, b"MZ")?;
    assert!(is_runnable_executable(&file));
    assert!(!is_runnable_executable(temp.path()));
    assert!(!is_runnable_executable(&temp.path().join("missing.exe")));
    Ok(())
}
