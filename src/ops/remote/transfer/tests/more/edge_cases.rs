//! Additional boundary and error paths.
use super::*;

struct FailingRemoteOps {
    is_dir: bool,
}

impl crate::remote::RemoteFs for FailingRemoteOps {
    fn list(&mut self, _dir: &RemotePath) -> Result<Vec<crate::models::DirEntry>, RemoteError> {
        Err(RemoteError::Failed("list failed"))
    }

    fn stat(&mut self, _path: &RemotePath) -> Result<RemoteMetadata, RemoteError> {
        Ok(RemoteMetadata {
            kind: if self.is_dir {
                crate::models::EntryKind::Directory
            } else {
                crate::models::EntryKind::File
            },
            size: crate::models::FileSize::from_bytes(0),
            modified: crate::models::Modified::new(std::time::UNIX_EPOCH),
            mode: None,
        })
    }

    fn mkdir(&mut self, _path: &RemotePath) -> Result<(), RemoteError> {
        Err(RemoteError::Failed("mkdir failed"))
    }

    fn remove_file(&mut self, _path: &RemotePath) -> Result<(), RemoteError> {
        Err(RemoteError::Failed("remove_file failed"))
    }

    fn rmdir(&mut self, _path: &RemotePath) -> Result<(), RemoteError> {
        Err(RemoteError::Failed("rmdir failed"))
    }
}

#[test]
fn remove_and_transfer_reject_root_and_missing_local_paths() {
    let temp = tempfile::TempDir::new().expect("temp");
    assert!(matches!(
        remove(&remote()),
        Err(RemoteError::InvalidInput(_))
    ));
    let missing = FileLocation::Local(temp.path().join("missing"));
    assert!(remove(&missing).is_err());
    assert!(transfer(&missing, &remote(), false).is_err());
}

#[test]
fn transfer_and_remove_propagate_remote_fs_errors() {
    let temp = tempfile::TempDir::new().expect("temp");
    let local_dir = temp.path().join("dir");
    fs::create_dir(&local_dir).expect("mkdir");
    let fail_dir_loc = FileLocation::Remote {
        link: RemoteLink::new(Box::new(FailingRemoteOps { is_dir: true })),
        path: RemotePath::root().join("x").expect("path"),
    };
    assert!(transfer(&FileLocation::Local(local_dir), &fail_dir_loc, false).is_err());
    let out = FileLocation::Local(temp.path().join("out"));
    assert!(transfer(&fail_dir_loc, &out, false).is_err());
    assert!(remove(&fail_dir_loc).is_err());

    let fail_file_loc = FileLocation::Remote {
        link: RemoteLink::new(Box::new(FailingRemoteOps { is_dir: false })),
        path: RemotePath::root().join("f").expect("path"),
    };
    assert!(remove(&fail_file_loc).is_err());
}

#[test]
fn copy_file_reports_local_and_remote_to_remote_errors() {
    let temp = tempfile::TempDir::new().expect("temp");
    let missing = FileLocation::Local(temp.path().join("missing.bin"));
    let dst_dir = temp.path().join("dst_dir");
    fs::create_dir(&dst_dir).expect("mkdir");
    let fail_loc = FileLocation::Remote {
        link: RemoteLink::new(Box::new(FailingRemoteOps { is_dir: false })),
        path: RemotePath::root().join("f").expect("path"),
    };
    assert!(copy_file(&missing, &fail_loc, None).is_err());
    assert!(copy_file(&missing, &FileLocation::Local(dst_dir.clone()), None).is_err());
    assert!(copy_file(&fail_loc, &FileLocation::Local(dst_dir), None).is_err());
    assert!(copy_file(&fail_loc, &fail_loc, Some(4)).is_err());
}
