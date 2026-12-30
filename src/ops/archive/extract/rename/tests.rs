//! Purpose: Ensure native exclusive rename preserves a claimed destination.

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
#[test]
fn a_native_exclusive_rename_preserves_both_files_when_the_name_is_taken() {
    use std::{fs, io};
    use tempfile::TempDir;

    let temp = TempDir::new().expect("temporary directory");
    let source = temp.path().join("member");
    let destination = temp.path().join("target");
    fs::write(&source, b"archive contents").expect("source");
    fs::write(&destination, b"existing contents").expect("destination");

    let error = super::exclusive(&source, &destination).expect_err("destination is taken");

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&source).unwrap(), b"archive contents");
    assert_eq!(fs::read(&destination).unwrap(), b"existing contents");
    fs::remove_file(&destination).expect("release target");
    super::exclusive(&source, &destination).expect("rename into vacant location");
    assert_eq!(fs::read(&destination).unwrap(), b"archive contents");
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn a_filesystem_without_the_native_flag_is_reported_as_unsupported() {
    let error = super::rename_error(rustix::io::Errno::INVAL);
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
}
