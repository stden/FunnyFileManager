//! Unit tests for `S3RemoteFs` and `connect_remote` using `StaticReplayClient`.

use super::super::{connect_remote, remote_fs::S3RemoteFs};
use super::{build_test_client, error_event, ok_event, replay_event, AwsHomeEnvGuard};
use crate::remote::{RemoteError, RemoteFs, UnixMode, WriteMode};
use crate::values::entry::EntryKind;
use crate::values::remote_path::RemotePath;

const BUCKETS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListAllMyBucketsResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <Buckets><Bucket><Name>alpha</Name></Bucket></Buckets>
</ListAllMyBucketsResult>"#;

const OBJECTS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <IsTruncated>false</IsTruncated>
  <CommonPrefixes><Prefix>docs/</Prefix></CommonPrefixes>
  <Contents><Key>note.txt</Key><Size>5</Size></Contents>
</ListBucketResult>"#;

const EMPTY_OBJECTS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <IsTruncated>false</IsTruncated>
</ListBucketResult>"#;

fn rp(text: &str) -> RemotePath {
    RemotePath::parse(text).expect("valid remote path")
}

#[test]
fn connect_remote_builds_boxed_fs_from_profile() {
    let dir = tempfile::tempdir().expect("tempdir");
    let _guard = AwsHomeEnvGuard::set(dir.path());
    assert!(connect_remote("default").is_ok());
}

#[test]
fn list_root_returns_buckets_and_bucket_returns_objects() {
    let client = build_test_client(vec![replay_event(BUCKETS_XML), replay_event(OBJECTS_XML)]);
    let mut fs = S3RemoteFs::from_client(client);
    let buckets = fs.list(&RemotePath::root()).expect("root listing");
    assert_eq!(buckets.len(), 1);
    assert_eq!(buckets[0].name, "alpha");
    assert_eq!(buckets[0].kind, EntryKind::Directory);
    let entries = fs.list(&rp("/alpha")).expect("bucket listing");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "docs");
    assert_eq!(entries[0].kind, EntryKind::Directory);
    assert_eq!(entries[1].name, "note.txt");
    assert_eq!(entries[1].size.bytes(), 5);
}

#[test]
fn upload_and_download_enforce_create_new_and_stream_bytes() {
    let client = build_test_client(vec![
        error_event(404),
        ok_event(),
        ok_event(),
        replay_event("hello"),
    ]);
    let mut fs = S3RemoteFs::from_client(client);
    let file = rp("/alpha/note.txt");
    let uploaded = fs
        .upload(&file, &mut b"hello".as_slice(), WriteMode::CreateNew)
        .expect("create new upload");
    assert_eq!(uploaded, 5);
    assert!(matches!(
        fs.upload(&file, &mut b"dup".as_slice(), WriteMode::CreateNew),
        Err(RemoteError::AlreadyExists(_))
    ));
    let mut out = Vec::new();
    assert_eq!(fs.download(&file, &mut out).expect("download"), 5);
    assert_eq!(out, b"hello");
}

#[test]
fn mkdir_rmdir_rename_replace_and_chmod_behave_for_s3() {
    let client = build_test_client(vec![
        ok_event(),
        replay_event(OBJECTS_XML),
        replay_event(EMPTY_OBJECTS_XML),
        ok_event(),
        error_event(404),
        ok_event(),
        ok_event(),
        ok_event(),
        ok_event(),
    ]);
    let mut fs = S3RemoteFs::from_client(client);
    fs.mkdir(&rp("/alpha/docs")).expect("mkdir");
    assert!(fs.rmdir(&rp("/alpha/docs")).is_err());
    fs.rmdir(&rp("/alpha/docs")).expect("empty rmdir");
    fs.rename(&rp("/alpha/a.txt"), &rp("/alpha/b.txt"))
        .expect("rename");
    fs.replace_file(&rp("/alpha/.tmp"), &rp("/alpha/b.txt"))
        .expect("replace");
    assert!(fs
        .chmod(&rp("/alpha/b.txt"), UnixMode::from_mode(0o644))
        .is_ok());
}

#[test]
fn validate_remove_blocks_root_and_buckets_and_default_allows() {
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![]));
    assert!(matches!(
        fs.validate_remove(&RemotePath::root()),
        Err(RemoteError::Unsupported(_))
    ));
    assert!(matches!(
        fs.validate_remove(&rp("/alpha")),
        Err(RemoteError::Unsupported(_))
    ));
    fs.validate_remove(&rp("/alpha/note.txt"))
        .expect("object delete validated");
    crate::remote::fake::FakeRemoteFs::default()
        .validate_remove(&rp("/dir"))
        .expect("default validate_remove");
}

#[test]
fn rename_moves_folder_marker_and_nested_objects() {
    let tree_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <IsTruncated>false</IsTruncated>
  <Contents><Key>docs/</Key><Size>0</Size></Contents>
  <Contents><Key>docs/sub/f.txt</Key><Size>5</Size></Contents>
</ListBucketResult>"#;
    let client = build_test_client(vec![
        error_event(404),
        error_event(404),
        error_event(404),
        replay_event(tree_xml),
        replay_event(EMPTY_OBJECTS_XML),
        ok_event(),
        ok_event(),
        ok_event(),
        ok_event(),
    ]);
    let mut fs = S3RemoteFs::from_client(client);
    fs.rename(&rp("/alpha/docs"), &rp("/alpha/archive"))
        .expect("folder rename");
}

#[test]
fn rename_folder_rejects_missing_and_self_nested_targets() {
    let client = build_test_client(vec![
        error_event(404),
        error_event(404),
        error_event(404),
        error_event(404),
        error_event(404),
        error_event(404),
        replay_event(EMPTY_OBJECTS_XML),
    ]);
    let mut fs = S3RemoteFs::from_client(client);
    assert!(matches!(
        fs.rename(&rp("/alpha/docs"), &rp("/alpha/docs/sub")),
        Err(RemoteError::InvalidInput(_))
    ));
    assert!(matches!(
        fs.rename(&rp("/alpha/missing"), &rp("/alpha/archive")),
        Err(RemoteError::NotFound(_))
    ));
}

mod errors;
mod folder_rename;
