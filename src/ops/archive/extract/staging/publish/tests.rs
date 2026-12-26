//! Purpose: Exercise restoring directory metadata when the handle is unusable for writes.

use super::restore_directory_metadata;
use std::{fs, io, path::Path};
use tempfile::TempDir;

#[test]
fn restoring_metadata_propagates_a_directory_timestamp_failure() {
    let directory = TempDir::new().expect("directory");
    let file =
        open_without_metadata_write_access(directory.path()).expect("read-only directory handle");
    let source = fs::metadata(directory.path()).expect("source metadata");

    let error = restore_directory_metadata(&file, &source)
        .expect_err("timestamps need a usable descriptor");

    #[cfg(target_os = "linux")]
    assert_eq!(
        error.raw_os_error(),
        Some(rustix::io::Errno::BADF.raw_os_error())
    );
    #[cfg(windows)]
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}

#[cfg(target_os = "linux")]
fn open_without_metadata_write_access(path: &Path) -> io::Result<fs::File> {
    use rustix::fs::{open, Mode, OFlags};

    let descriptor = open(path, OFlags::PATH | OFlags::DIRECTORY, Mode::empty())?;
    Ok(fs::File::from(descriptor))
}

#[cfg(windows)]
fn open_without_metadata_write_access(path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES,
    };

    fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
}
