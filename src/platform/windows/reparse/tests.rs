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

#[test]
fn the_reparse_probe_reads_a_real_link_and_tolerates_unavailable_data() -> io::Result<()> {
    let dir = TempDir::new()?;
    let target = dir.path().join("target");
    fs::create_dir(&target)?;
    let link = dir.path().join("linked");
    crate::test_support::make_dir_link(&target, &link)?;
    assert!(!is_runnable_executable(&link));
    assert!(supported_link(&link));
    let bytes = read_reparse_buffer(&link).expect("NTFS reparse data");
    assert!(bytes.len() >= 8);
    assert!(!is_uninstalled_appexeclink(&bytes));
    assert!(read_reparse_buffer(&target).is_none());
    assert!(read_reparse_buffer(&dir.path().join("missing")).is_none());
    Ok(())
}
