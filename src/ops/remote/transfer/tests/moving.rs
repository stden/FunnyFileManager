//! Purpose: Check that cross-endpoint moves preserve changes made during a transfer.

use super::*;
use crate::models::DirEntry;
use crate::remote::{RemoteFs, UnixMode, WriteMode};
use std::io::{self, Read};
use std::path::PathBuf;

struct ChangingTarget {
    remote: FakeRemoteFs,
    change: Option<Box<dyn FnOnce() -> io::Result<()> + Send>>,
}

impl RemoteFs for ChangingTarget {
    fn list(&mut self, dir: &RemotePath) -> Result<Vec<DirEntry>, RemoteError> {
        self.remote.list(dir)
    }

    fn mkdir(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        self.remote.mkdir(path)
    }

    fn chmod(&mut self, path: &RemotePath, mode: UnixMode) -> Result<(), RemoteError> {
        self.remote.chmod(path, mode)
    }

    fn upload(
        &mut self,
        path: &RemotePath,
        input: &mut dyn Read,
        mode: WriteMode,
    ) -> Result<u64, RemoteError> {
        let length = self.remote.upload(path, input, mode)?;
        if let Some(change) = self.change.take() {
            change()?;
        }
        Ok(length)
    }

    fn download(
        &mut self,
        path: &RemotePath,
        output: &mut dyn io::Write,
    ) -> Result<u64, RemoteError> {
        self.remote.download(path, output)
    }
}

fn destination_that_changes_source(
    change: impl FnOnce() -> io::Result<()> + Send + 'static,
) -> FileLocation {
    FileLocation::Remote {
        link: RemoteLink::new(Box::new(ChangingTarget {
            remote: FakeRemoteFs::default(),
            change: Some(Box::new(change)),
        })),
        path: RemotePath::parse("/moved").expect("destination path"),
    }
}

fn write_to_source_on_upload(path: PathBuf) -> FileLocation {
    destination_that_changes_source(move || fs::write(path, b"new local data"))
}

fn assert_remote_bytes(destination: &FileLocation) {
    let FileLocation::Remote { link, path } = destination else {
        panic!("expected a remote destination");
    };
    let mut bytes = Vec::new();
    link.lock().download(path, &mut bytes).expect("copied file");
    assert_eq!(bytes, b"original");
}

#[test]
fn a_file_added_during_a_cross_endpoint_move_stays_in_the_source() {
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let source = temp.path().join("source");
    fs::create_dir(&source).expect("source directory");
    let original = source.join("original.txt");
    fs::write(&original, b"original").expect("original file");
    let added = source.join("added.txt");
    let destination = write_to_source_on_upload(added.clone());

    let result = transfer(&FileLocation::Local(source), &destination, true);

    assert_eq!(
        fs::read(added).expect("added file survives"),
        b"new local data"
    );
    assert!(!original.exists());
    assert_remote_bytes(&destination.child("original.txt").expect("copied path"));
    let error = result.expect_err("the move left files in the source");
    assert!(error.to_string().contains("/moved"));
}

#[test]
fn a_file_changed_during_a_cross_endpoint_move_stays_in_the_source() {
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let source = temp.path().join("original.txt");
    fs::write(&source, b"original").expect("original file");
    let destination = write_to_source_on_upload(source.clone());

    let result = transfer(&FileLocation::Local(source.clone()), &destination, true);

    assert_eq!(
        fs::read(source).expect("changed file survives"),
        b"new local data"
    );
    assert_remote_bytes(&destination);
    let error = result.expect_err("the move retained the modified original");
    assert!(error.to_string().contains("original.txt"));
}

#[test]
fn a_replacement_with_the_same_size_and_timestamp_is_not_removed() {
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let source = temp.path().join("original.txt");
    let moved_away = temp.path().join("saved.txt");
    fs::write(&source, b"original").expect("original file");
    let original_time = fs::metadata(&source)
        .expect("original metadata")
        .modified()
        .expect("mtime");
    let changed = source.clone();
    let destination = destination_that_changes_source(move || {
        fs::rename(&changed, moved_away)?;
        fs::write(&changed, b"replaced")?;
        let replacement = fs::OpenOptions::new().write(true).open(changed)?;
        replacement.set_times(fs::FileTimes::new().set_modified(original_time))
    });

    let result = transfer(&FileLocation::Local(source.clone()), &destination, true);

    assert_eq!(fs::read(source).expect("replacement survives"), b"replaced");
    assert_remote_bytes(&destination);
    assert!(matches!(result, Err(RemoteError::MoveIncomplete { .. })));
}

#[test]
fn remote_move_keeps_an_unverifiable_file_and_removes_confirmed_siblings() {
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let link = RemoteLink::new(Box::new(FakeRemoteFs::with_files(&[(
        "/tree/a-unknown",
        3,
    )])));
    let known = RemotePath::parse("/tree/z-known").expect("known path");
    link.lock()
        .upload(&known, &mut b"original".as_slice(), WriteMode::CreateNew)
        .expect("seed a file with a timestamp");
    let source = FileLocation::Remote {
        link: link.clone(),
        path: RemotePath::parse("/tree").expect("source path"),
    };
    let target = temp.path().join("moved");

    let result = transfer(&source, &FileLocation::Local(target.clone()), true);

    assert!(metadata(&source.child("a-unknown").expect("unknown source")).is_ok());
    assert!(link.lock().stat(&known).is_err());
    assert_eq!(
        fs::read(target.join("a-unknown")).expect("uncertain copy"),
        [0; 3]
    );
    assert_eq!(
        fs::read(target.join("z-known")).expect("confirmed copy"),
        b"original"
    );
    let error = result.expect_err("reports the unverifiable source");
    assert!(
        matches!(error, RemoteError::MoveIncomplete { source, .. } if source == "/tree/a-unknown")
    );
}

#[test]
fn moving_a_root_is_refused_before_creating_a_destination() {
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let path = temp.path().join("moved");
    let destination = FileLocation::Local(path.clone());

    assert!(matches!(
        transfer(&remote(), &destination, true),
        Err(RemoteError::InvalidInput(_))
    ));
    assert!(!path.exists());
}
