//! Purpose: Exercise installer failures before download and during local archive handling.

use super::{archive, download, unpack, verify};
use crate::lsp::install::{fixtures::Packages, launch, InstallError};
use std::{fs, io::ErrorKind, sync::atomic::AtomicBool};
use tempfile::TempDir;

#[test]
fn invalid_url_and_missing_curl_prevent_the_download() {
    let root = TempDir::new().unwrap();
    let packages = Packages::new();
    let stop = AtomicBool::new(false);
    let checksum = "0".repeat(64);
    assert_eq!(
        download("server.tar.gz", &checksum, root.path(), &stop, &packages),
        Err(InstallError::Recipe)
    );
    fs::remove_file(packages.root.path().join(launch::executable("curl"))).unwrap();
    assert!(matches!(
        download(
            "https://example.com/server.tar.gz",
            &checksum,
            root.path(),
            &stop,
            &packages,
        ),
        Err(InstallError::Missing(_))
    ));
    assert!(packages.calls.borrow().is_empty());
    assert!(!root.path().join("server.tar.gz").exists());
}

#[test]
fn checksum_verification_reports_a_missing_file_and_honors_cancellation() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("download");
    let checksum = "0".repeat(64);
    assert_eq!(
        verify(&path, &checksum, &AtomicBool::new(false)),
        Err(InstallError::Io(ErrorKind::NotFound))
    );
    fs::write(&path, b"downloaded archive").unwrap();
    assert_eq!(
        verify(&path, &checksum, &AtomicBool::new(true)),
        Err(InstallError::Cancelled)
    );
}

#[test]
fn extraction_preserves_a_file_blocking_the_destination_directory() {
    let root = TempDir::new().unwrap();
    let blocker = root.path().join("bin");
    fs::write(&blocker, b"existing file").unwrap();
    let data = archive(tar::EntryType::Regular);
    assert!(matches!(
        unpack(data.as_slice(), root.path(), &AtomicBool::new(false)),
        Err(InstallError::Io(_))
    ));
    assert_eq!(fs::read(blocker).unwrap(), b"existing file");
}

#[test]
fn extraction_preserves_a_directory_at_the_destination_file() {
    let root = TempDir::new().unwrap();
    let blocker = root.path().join("bin/server");
    fs::create_dir_all(&blocker).unwrap();
    let data = archive(tar::EntryType::Regular);
    assert!(matches!(
        unpack(data.as_slice(), root.path(), &AtomicBool::new(false)),
        Err(InstallError::Io(_))
    ));
    assert!(blocker.is_dir());
}

#[test]
fn extraction_fails_on_corrupt_archive_and_pre_cancelled_stop() {
    let root = TempDir::new().unwrap();
    let data = archive(tar::EntryType::Regular);
    assert_eq!(
        unpack(data.as_slice(), root.path(), &AtomicBool::new(true)),
        Err(InstallError::Cancelled)
    );
    assert!(unpack(
        &b"not-a-valid-tar-archive"[..],
        root.path(),
        &AtomicBool::new(false)
    )
    .is_err());
}
