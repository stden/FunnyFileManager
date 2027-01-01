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

struct RejectBucketRemove;

impl crate::remote::RemoteFs for RejectBucketRemove {
    fn list(&mut self, _dir: &RemotePath) -> Result<Vec<crate::models::DirEntry>, RemoteError> {
        panic!("list must not run before validate_remove rejects a bucket");
    }

    fn remove_file(&mut self, _path: &RemotePath) -> Result<(), RemoteError> {
        panic!("remove_file must not run when validate_remove rejects");
    }

    fn validate_remove(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        if path.as_str() == "/alpha" {
            return Err(RemoteError::Unsupported("removing an S3 bucket"));
        }
        Ok(())
    }
}

#[test]
fn remove_calls_validate_remove_before_walking_children() {
    let link = RemoteLink::new(Box::new(RejectBucketRemove));
    let bucket = FileLocation::Remote {
        link,
        path: RemotePath::parse("/alpha").expect("bucket path"),
    };
    assert!(matches!(
        remove(&bucket),
        Err(RemoteError::Unsupported("removing an S3 bucket"))
    ));
}

struct FailingChmodTarget;

impl crate::remote::RemoteFs for FailingChmodTarget {
    fn list(&mut self, _dir: &RemotePath) -> Result<Vec<crate::models::DirEntry>, RemoteError> {
        Ok(Vec::new())
    }

    fn upload(
        &mut self,
        _path: &RemotePath,
        input: &mut dyn std::io::Read,
        _mode: crate::remote::WriteMode,
    ) -> Result<u64, RemoteError> {
        let mut sink = Vec::new();
        input.read_to_end(&mut sink)?;
        Ok(u64::try_from(sink.len()).unwrap_or(u64::MAX))
    }

    fn chmod(
        &mut self,
        _path: &RemotePath,
        _mode: crate::remote::UnixMode,
    ) -> Result<(), RemoteError> {
        Err(RemoteError::Failed("chmod denied"))
    }
}

#[test]
fn real_remote_chmod_errors_still_propagate_during_transfer() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let local_src = temp.path().join("seed.txt");
    fs::write(&local_src, b"ok").expect("seed");
    let src_host = remote();
    let src_file = src_host.child("mode.txt").expect("src child");
    transfer(&FileLocation::Local(local_src), &src_file, false).expect("seed");
    chmod(&src_file, crate::remote::UnixMode::from_mode(0o644)).expect("mode");
    let dst_file = FileLocation::Remote {
        link: RemoteLink::new(Box::new(FailingChmodTarget)),
        path: RemotePath::root(),
    }
    .child("mode.txt")
    .expect("dst");
    assert_eq!(
        transfer(&src_file, &dst_file, false),
        Err(RemoteError::Failed("chmod denied"))
    );
}

mod edge_cases;
