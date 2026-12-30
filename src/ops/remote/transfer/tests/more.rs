//! Local and remote transfers retain their safety rules for moves and errors.
use super::*;

#[test]
fn move_between_two_hosts_copies_the_complete_tree_before_removing_source() {
    let source_root = remote();
    let target_root = remote();
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let local = temp.path().join("tree");
    fs::create_dir_all(local.join("nested")).expect("directory");
    fs::write(local.join("nested/file"), b"payload").expect("file");
    let source = source_root.child("tree").expect("remote source");
    transfer(&FileLocation::Local(local), &source, false).expect("seed");
    let target = target_root.child("copy").expect("target");
    transfer(&source, &target, true).expect("cross-host move");
    assert!(metadata(&source).is_err());
    let downloaded = FileLocation::Local(temp.path().join("downloaded"));
    transfer(&target, &downloaded, false).expect("download");
    assert_eq!(
        fs::read(temp.path().join("downloaded/nested/file")).expect("file"),
        b"payload"
    );
}

#[test]
fn same_host_move_renames_tree_and_rejects_a_destination_inside_itself() {
    let host = remote();
    let source = host.child("source").expect("source");
    mkdir(&source).expect("directory");
    let nested = source.child("nested").expect("child");
    assert!(matches!(
        transfer(&source, &nested, true),
        Err(RemoteError::InvalidInput(_))
    ));
    assert!(metadata(&source).is_ok());
    let target = host.child("renamed").expect("target");
    transfer(&source, &target, true).expect("rename");
    assert!(metadata(&source).is_err());
    assert!(metadata(&target).expect("destination").kind.is_dir());
}

#[test]
fn local_copy_into_self_is_rejected_and_local_tree_can_be_removed() {
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let source = temp.path().join("source");
    fs::create_dir_all(source.join("nested")).expect("directory");
    fs::write(source.join("nested/file"), b"content").expect("file");
    let location = FileLocation::Local(source.clone());
    let inside = FileLocation::Local(source.join("nested/copy"));
    assert!(matches!(
        transfer(&location, &inside, false),
        Err(RemoteError::InvalidInput(_))
    ));
    assert!(source.join("nested/file").exists());
    remove(&location).expect("remove tree");
    assert!(!source.exists());
}

#[cfg(unix)]
#[test]
fn symbolic_link_copy_and_permission_change_are_refused() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::TempDir::new().expect("temporary directory");
    let actual = temp.path().join("actual");
    let link = temp.path().join("link");
    fs::write(&actual, b"original").expect("file");
    symlink(&actual, &link).expect("symlink");
    let source = FileLocation::Local(link);
    assert!(matches!(
        transfer(&source, &remote().child("copy").expect("target"), false),
        Err(RemoteError::Unsupported(_))
    ));
    assert!(matches!(
        chmod(&source, crate::remote::UnixMode::from_mode(0o600)),
        Err(RemoteError::Unsupported(_))
    ));
    remove(&source).expect("remove link");
    assert_eq!(fs::read(actual).expect("original remains"), b"original");
}

#[test]
fn local_chmod_succeeds_on_regular_files_across_platforms() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let file = temp.path().join("mode.txt");
    fs::write(&file, b"ok").expect("write");
    chmod(
        &FileLocation::Local(file),
        crate::remote::UnixMode::from_mode(0o600),
    )
    .expect("chmod");
}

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
