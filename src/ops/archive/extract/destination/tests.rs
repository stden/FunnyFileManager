//! Purpose: Exercise extraction recovery after an interruption during publication.

use super::{publish_new, Recovery, Stage};
use crate::models::{App, Panel};
use crate::ops::archive::extract::{record_extraction_failure, staging::settle_with};
use std::{fs, io, path::Path};
use tempfile::TempDir;

#[test]
fn a_failed_second_publish_keeps_the_rest_and_identifies_the_completed_entry() {
    let temp = TempDir::new().expect("temporary directory");
    let destination = temp.path().join("output");
    fs::create_dir(&destination).expect("destination");
    fs::write(destination.join("existing"), b"own data").expect("existing file");
    let stage = Stage::prepare(&destination).expect("prepare staging");
    let contents = stage.contents();
    for name in ["one", "two"] {
        fs::write(contents.join(name), name.as_bytes()).expect("archive member");
    }

    let mut renamed = None;
    let outcome = settle_with(&contents, &destination, |source, target| {
        if renamed.is_some() {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied));
        }
        fs::rename(source, target)?;
        renamed = source.file_name().map(std::path::PathBuf::from);
        Ok(())
    });
    let error = stage
        .finish("sample.tar", outcome)
        .expect_err("extraction stopped partway");
    let recovery = Recovery::of(&error).expect("partial publication is reported");

    let applied = renamed.expect("at least one member was published");
    assert_eq!(recovery.published(), std::slice::from_ref(&applied));
    assert!(error.to_string().contains("sample.tar"));
    assert!(error.to_string().contains(&contents.display().to_string()));
    assert_recovery_files(&contents, &destination, &applied);
    assert_transcript(temp.path(), &error, &applied);
}

fn assert_recovery_files(contents: &Path, destination: &Path, applied: &Path) {
    assert_eq!(fs::read(destination.join("existing")).unwrap(), b"own data");
    assert_eq!(
        fs::read(destination.join(applied)).unwrap(),
        applied.to_str().unwrap().as_bytes()
    );
    assert_eq!(fs::read_dir(contents).unwrap().count(), 1);
    assert!(!contents.join(applied).exists());
}

fn assert_transcript(root: &Path, error: &io::Error, applied: &Path) {
    let panel = || Panel::new(root.to_path_buf()).expect("panel");
    let mut app = App::with_panels(panel(), panel());
    record_extraction_failure(&mut app, error);
    let lines = app.console.visible(10);
    assert!(lines.iter().any(|line| line
        .text()
        .contains(&format!("Extracted: {}", applied.display()))));
    assert!(lines
        .iter()
        .any(|line| line.text().contains("remaining files in")));
}

#[test]
fn an_unsupported_atomic_publish_falls_back_to_an_exclusively_created_directory() {
    let temp = TempDir::new().expect("temporary directory");
    let destination = temp.path().join("output");
    let stage = Stage::prepare(&destination).expect("prepare staging");
    let contents = stage.contents();
    fs::write(contents.join("member"), b"content").expect("member");

    publish_new(&contents, &destination, |_, _| {
        Err(io::ErrorKind::Unsupported.into())
    })
    .expect("fallback publish");

    assert_eq!(fs::read(destination.join("member")).unwrap(), b"content");
}

#[test]
fn a_new_destination_keeps_the_directory_that_appeared_during_staging() {
    let temp = TempDir::new().expect("temporary directory");
    let destination = temp.path().join("output");
    let stage = Stage::prepare(&destination).expect("prepare staging");
    fs::write(stage.contents().join("member"), b"staged").expect("archive member");
    fs::create_dir(&destination).expect("other process creates destination");

    let error = stage
        .publish("sample.tar")
        .expect_err("destination now exists");

    assert!(error.to_string().starts_with("sample.tar:"));
    assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
}

#[test]
fn a_new_destination_with_a_trailing_dot_is_published() {
    let temp = TempDir::new().expect("temporary directory");
    let destination = temp.path().join("output");
    let stage = Stage::prepare(&destination.join(".")).expect("prepare staging");
    fs::write(stage.contents().join("member"), b"content").expect("archive member");

    stage.publish("sample.tar").expect("publish");

    assert_eq!(fs::read(destination.join("member")).unwrap(), b"content");
}

/// Every platform refuses an interior NUL before asking the filesystem.
#[test]
fn a_destination_the_system_cannot_look_up_reports_why() {
    let error = Stage::prepare(Path::new("nul\0byte"))
        .err()
        .expect("lookup failed");

    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[cfg(unix)]
#[test]
fn a_destination_with_a_non_directory_parent_reports_the_lookup_error() {
    let temp = TempDir::new().expect("temporary directory");
    let file = temp.path().join("file");
    fs::write(&file, b"regular file").expect("file");

    let error = Stage::prepare(&file.join("output"))
        .err()
        .expect("lookup failed");

    assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
}
