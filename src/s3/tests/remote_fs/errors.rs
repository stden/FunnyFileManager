//! S3 object operations reject bucket paths, destination conflicts and failed requests.

use super::super::{ReplayEvent, Request, Response, SdkBody};
use super::*;

#[test]
fn a_bucket_is_not_an_object() {
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![]));
    let bucket = rp("/alpha/");
    let root = RemotePath::root();
    assert!(matches!(
        fs.download(&bucket, &mut Vec::new()),
        Err(RemoteError::Unsupported(_))
    ));
    assert!(matches!(
        fs.upload(&root, &mut &[0][..], WriteMode::CreateNew),
        Err(RemoteError::Unsupported(_))
    ));
    assert!(matches!(
        fs.mkdir(&root),
        Err(RemoteError::AlreadyExists(_))
    ));
    assert!(matches!(
        fs.mkdir(&bucket),
        Err(RemoteError::Unsupported(_))
    ));
}

#[test]
fn removing_or_replacing_a_bucket_is_unsupported() {
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![]));
    let bucket = rp("/alpha/");
    let root = RemotePath::root();
    assert!(matches!(
        fs.remove_file(&bucket),
        Err(RemoteError::Unsupported(_))
    ));
    assert!(matches!(
        fs.rmdir(&bucket),
        Err(RemoteError::Unsupported(_))
    ));
    assert!(matches!(
        fs.rename(&root, &bucket),
        Err(RemoteError::Unsupported(_))
    ));
    assert!(matches!(
        fs.replace_file(&bucket, &root),
        Err(RemoteError::Unsupported(_))
    ));
}

#[test]
fn list_an_object_prefix_remove_a_file_and_refuse_overwrite() {
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![
        replay_event(EMPTY_OBJECTS_XML),
        ok_event(),
        ok_event(),
    ]));
    let file = rp("/alpha/note");
    assert_eq!(
        fs.list(&file).unwrap(),
        Vec::<crate::models::DirEntry>::new()
    );
    fs.remove_file(&file).unwrap();
    assert!(matches!(
        fs.rename(&file, &rp("/alpha/taken")),
        Err(RemoteError::AlreadyExists(_))
    ));
}

#[test]
fn denied_s3_requests_report_the_failed_operation() {
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![
        error_event(403),
        error_event(403),
        error_event(403),
    ]));
    let file = rp("/alpha/note");
    assert!(matches!(
        fs.download(&file, &mut Vec::new()),
        Err(RemoteError::Failed("S3 download failed"))
    ));
    assert!(matches!(
        fs.mkdir(&file),
        Err(RemoteError::Failed("S3 upload failed"))
    ));
    assert!(matches!(
        fs.upload(&file, &mut &[0][..], WriteMode::CreateNew),
        Err(RemoteError::Failed(
            "failed to inspect destination S3 object"
        ))
    ));
}

fn response(body: SdkBody, length: u64) -> ReplayEvent {
    ReplayEvent::new(
        Request::builder()
            .uri("https://s3.us-east-1.amazonaws.com/")
            .body(SdkBody::empty())
            .unwrap(),
        Response::builder()
            .status(200)
            .header("content-length", length)
            .body(body)
            .unwrap(),
    )
}

#[test]
fn transfer_size_limits_are_checked_before_writing() {
    let limit = 100 * 1024 * 1024;
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![response(
        SdkBody::empty(),
        limit + 1,
    )]));
    let file = rp("/alpha/file");
    let mut out = Vec::new();
    assert!(matches!(
        fs.download(&file, &mut out),
        Err(RemoteError::InvalidInput(_))
    ));
    assert_eq!(out.as_slice(), b"");
    assert!(matches!(
        fs.upload(&file, &mut std::io::repeat(0), WriteMode::Overwrite),
        Err(RemoteError::InvalidInput(_))
    ));
}

#[test]
fn broken_response_bodies_leave_the_output_empty() {
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![response(SdkBody::taken(), 10)]));
    let mut out = Vec::new();
    assert!(matches!(
        fs.download(&rp("/alpha/file"), &mut out),
        Err(RemoteError::Failed("S3 response stream failed"))
    ));
    assert_eq!(out.as_slice(), b"");
}
