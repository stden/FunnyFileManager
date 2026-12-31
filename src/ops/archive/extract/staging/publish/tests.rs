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

#[test]
fn merge_propagates_missing_staged_and_copy_fallback_errors() {
    let temp = TempDir::new().expect("temp");
    let staged = temp.path().join("staged");
    let dest = temp.path().join("dest");
    fs::create_dir_all(&dest).expect("dest");
    assert!(super::merge(&staged, &dest, |_, _| Ok(())).is_err());

    fs::create_dir_all(staged.join("sub")).expect("staged/sub");
    fs::write(staged.join("sub/file.txt"), b"hello").expect("file");
    assert!(super::merge(&staged, &dest, |_, _| {
        Err(io::Error::new(io::ErrorKind::Unsupported, "xdev"))
    })
    .is_ok());
    assert_eq!(fs::read(dest.join("sub/file.txt")).unwrap(), b"hello");

    let clash_staged = temp.path().join("clash");
    fs::create_dir_all(clash_staged.join("sub")).expect("clash/sub");
    fs::write(clash_staged.join("sub/file.txt"), b"new").expect("clash file");
    assert!(super::merge(&clash_staged, &dest, |_, _| Ok(())).is_err());
}

#[test]
fn merge_propagates_directory_collisions_and_unsupported_rename_copies() {
    let temp = TempDir::new().expect("temp");
    // Directory target fails copy_file's creation / overwrite path.
    let bad_file_staged = temp.path().join("badfile");
    fs::create_dir_all(bad_file_staged.join("dir_target")).expect("sub");
    fs::write(bad_file_staged.join("dir_target/item"), b"x").expect("item");
    let blocker = temp.path().join("blocker");
    fs::create_dir_all(&blocker).expect("blocker");
    assert!(
        super::merge(&bad_file_staged, &blocker.join("missing\0dir"), |_, _| Ok(
            ()
        ))
        .is_err()
    );
    // Directory in staged colliding with file in destination.
    let file_dest = temp.path().join("file_dest");
    fs::create_dir_all(&file_dest).expect("file_dest");
    fs::write(file_dest.join("dir_target"), b"file").expect("file");
    assert!(super::merge(&bad_file_staged, &file_dest, |_, _| Ok(())).is_err());

    let copy_staged = temp.path().join("copy_err");
    fs::create_dir_all(copy_staged.join("nested")).expect("nested");
    fs::write(copy_staged.join("nested/file"), b"x").expect("file");
    let copy_dest = temp.path().join("copy_dest");
    fs::create_dir_all(&copy_dest).expect("copy_dest");
    assert!(super::merge(&copy_staged, &copy_dest, |_, _| {
        Err(io::Error::new(io::ErrorKind::Unsupported, "xdev"))
    })
    .is_ok());
}
