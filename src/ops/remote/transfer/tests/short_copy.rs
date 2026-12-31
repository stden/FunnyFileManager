//! Purpose: A successful but short remote read cannot authorize removal of the source.

use super::*;
use crate::models::{DirEntry, EntryKind, FileSize, Modified};
use crate::remote::RemoteFs;
use std::io::Write;

#[derive(Default)]
struct ShortRead {
    removed: bool,
}

impl RemoteFs for ShortRead {
    fn list(&mut self, _path: &RemotePath) -> Result<Vec<DirEntry>, RemoteError> {
        Ok(Vec::new())
    }

    fn stat(&mut self, path: &RemotePath) -> Result<RemoteMetadata, RemoteError> {
        if self.removed {
            return Err(RemoteError::NotFound(path.clone()));
        }
        Ok(RemoteMetadata {
            kind: EntryKind::File,
            size: FileSize::from_bytes(8),
            modified: Modified::new(std::time::UNIX_EPOCH),
            mode: None,
        })
    }

    fn download(&mut self, _path: &RemotePath, output: &mut dyn Write) -> Result<u64, RemoteError> {
        output.write_all(b"ok")?;
        Ok(2)
    }

    fn remove_file(&mut self, _path: &RemotePath) -> Result<(), RemoteError> {
        self.removed = true;
        Ok(())
    }
}

#[test]
fn a_short_download_leaves_the_original_on_the_remote_host() {
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let source = FileLocation::Remote {
        link: RemoteLink::new(Box::new(ShortRead::default())),
        path: RemotePath::parse("/source.txt").expect("source path"),
    };
    let path = temp.path().join("copy.txt");
    let destination = FileLocation::Local(path.clone());

    let result = transfer(&source, &destination, true);

    assert!(
        metadata(&source).is_ok(),
        "a short copy must leave the source intact"
    );
    assert!(result.is_err(), "a short copy must be reported");
    assert!(
        !path.exists(),
        "a short download must not leave a partial file"
    );
}
