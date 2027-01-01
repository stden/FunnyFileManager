//! Purpose: Exercise extraction on a filesystem that lacks an exclusive rename.

use super::super::{settle_with, Partial};
use std::{fs, io::ErrorKind};
use tempfile::TempDir;

#[test]
fn staged_tree_is_published_when_the_filesystem_cannot_rename_exclusively() {
    let staging = TempDir::new().expect("staging");
    let destination = TempDir::new().expect("destination");
    let nested = staging.path().join("nested");
    fs::create_dir(&nested).expect("nested directory");
    fs::write(nested.join("member"), b"content").expect("member");

    settle_with(staging.path(), destination.path(), |_, _| {
        Err(ErrorKind::Unsupported.into())
    })
    .expect("publish on a filesystem without the no-replace rename flag");

    assert_eq!(
        fs::read(destination.path().join("nested/member")).unwrap(),
        b"content"
    );
    assert!(!nested.exists());
}

#[test]
fn a_portable_copy_does_not_replace_a_name_claimed_after_preflight() {
    let staging = TempDir::new().expect("staging");
    let destination = TempDir::new().expect("destination");
    fs::write(staging.path().join("member"), b"content").expect("member");

    let error = settle_with(staging.path(), destination.path(), |_, path| {
        fs::write(path, b"other writer")?;
        Err(ErrorKind::Unsupported.into())
    })
    .expect_err("destination already claimed");

    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert_eq!(
        fs::read(destination.path().join("member")).unwrap(),
        b"other writer"
    );
    assert_eq!(fs::read(staging.path().join("member")).unwrap(), b"content");
}

#[test]
fn an_interrupted_portable_copy_reports_the_output_name_and_keeps_staging() {
    let staging = TempDir::new().expect("staging");
    let destination = TempDir::new().expect("destination");
    fs::write(staging.path().join("member"), b"content").expect("member");

    let result = crate::utils::FORCE_TIMES_FAILURE.with(|fail| {
        let previous = fail.replace(true);
        let result = settle_with(staging.path(), destination.path(), |_, _| {
            Err(ErrorKind::Unsupported.into())
        });
        fail.set(previous);
        result
    });
    let error = result.expect_err("copy could not finish setting metadata");

    let partial = error.get_ref().unwrap().downcast_ref::<Partial>().unwrap();
    assert_eq!(partial.published().len(), 0);
    assert!(partial.to_string().contains("member"));
    assert_eq!(fs::read(staging.path().join("member")).unwrap(), b"content");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let output = fs::metadata(destination.path().join("member")).expect("incomplete output");
        assert_eq!(output.permissions().mode() & 0o077, 0);
    }
}
