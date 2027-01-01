//! Purpose: asking about one S3 path must not enumerate its parent folder.

use super::super::remote_fs::S3RemoteFs;
use super::*;
use crate::remote::{RemoteError, RemoteFs};
use crate::values::entry::EntryKind;
use crate::values::remote_path::RemotePath;

const NOTHING: &str = r#"<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Name>b</Name><IsTruncated>false</IsTruncated></ListBucketResult>"#;
const ONE_KEY: &str = r#"<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Name>b</Name><IsTruncated>true</IsTruncated><NextContinuationToken>more</NextContinuationToken><Contents><Key>dir/sub/x</Key><Size>1</Size></Contents></ListBucketResult>"#;

fn head(status: u16) -> ReplayEvent {
    ReplayEvent::new(
        Request::builder()
            .uri("https://s3.us-east-1.amazonaws.com/")
            .body(SdkBody::empty())
            .expect("request"),
        Response::builder()
            .status(status)
            .header("content-length", "5")
            .header("last-modified", "Wed, 21 Oct 2015 07:28:00 GMT")
            .body(SdkBody::empty())
            .expect("response"),
    )
}

/// A filesystem over `events`, and the handle that shows what it asked.
fn fs_over(events: Vec<ReplayEvent>) -> (S3RemoteFs, StaticReplayClient) {
    let http = StaticReplayClient::new(events);
    (S3RemoteFs::from_client(client_over(http.clone())), http)
}

fn asked(http: &StaticReplayClient) -> Vec<String> {
    http.actual_requests()
        .map(|request| format!("{} {}", request.method(), request.uri()))
        .collect()
}

fn path(text: &str) -> RemotePath {
    RemotePath::parse(text).expect("path")
}

#[test]
fn a_file_is_asked_about_by_its_own_key() {
    let (mut fs, http) = fs_over(vec![replay_event(NOTHING), head(200)]);
    let outcome = fs.stat(&path("/b/dir/note.txt"));
    let requests = asked(&http);
    assert!(
        requests.iter().all(|request| request.contains("note.txt")),
        "the parent was listed: {requests:?}"
    );
    assert_eq!(requests.len(), 2, "{requests:?}");
    let facts = outcome.expect("stat");
    assert_eq!((facts.kind, facts.size.bytes()), (EntryKind::File, 5));
    assert_eq!(facts.mode, None);
    assert!(facts.modified != crate::values::entry::Modified::UNKNOWN);
}

/// A folder wins over an object of the same name, as in the listing, where
/// folders come first: a removal must reach the folder, not the object.
#[test]
fn a_folder_is_recognised_by_one_key_under_it() {
    let (mut fs, http) = fs_over(vec![replay_event(ONE_KEY)]);
    let facts = fs.stat(&path("/b/dir/sub")).expect("stat");
    assert_eq!(facts.kind, EntryKind::Directory);
    let requests = asked(&http);
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert!(requests[0].contains("max-keys=1"), "{requests:?}");
}

#[test]
fn a_missing_key_is_not_found_and_a_refusal_is_not() {
    let (mut fs, _http) = fs_over(vec![replay_event(NOTHING), head(404)]);
    let target = path("/b/absent");
    assert_eq!(fs.stat(&target), Err(RemoteError::NotFound(target.clone())));
    let (mut fs, _http) = fs_over(vec![replay_event(NOTHING), head(403)]);
    assert!(matches!(fs.stat(&target), Err(RemoteError::Failed(_))));
    let (mut fs, _http) = fs_over(vec![head(403)]);
    assert_eq!(
        fs.stat(&target),
        Err(RemoteError::Failed("failed to inspect an S3 folder"))
    );
}

#[test]
fn a_bucket_is_found_in_the_bucket_list() {
    let buckets = r#"<ListAllMyBucketsResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Buckets><Bucket><Name>alpha</Name></Bucket></Buckets></ListAllMyBucketsResult>"#;
    let (mut fs, _http) = fs_over(vec![replay_event(buckets)]);
    let facts = fs.stat(&path("/alpha")).expect("stat");
    assert_eq!(facts.kind, EntryKind::Directory);
}
