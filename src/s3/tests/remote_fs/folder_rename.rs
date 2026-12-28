//! S3 folder renames stop safely on conflicts, denied listings and endless pages.

use super::*;

fn listing(keys: &[&str], next: Option<&str>) -> String {
    let contents = keys
        .iter()
        .map(|key| format!("<Contents><Key>{key}</Key><Size>1</Size></Contents>"))
        .collect::<Vec<_>>()
        .concat();
    let token = next
        .map_or_default(|token| format!("<NextContinuationToken>{token}</NextContinuationToken>"));
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><IsTruncated>{}</IsTruncated>{token}{contents}</ListBucketResult>"#,
        next.is_some()
    )
}

/// Rename `/alpha/docs` when neither name is an object, so `events` answer the folder steps.
fn rename_docs(events: Vec<super::super::ReplayEvent>) -> Result<(), RemoteError> {
    let mut replies = vec![error_event(404), error_event(404), error_event(404)];
    replies.extend(events);
    S3RemoteFs::from_client(build_test_client(replies))
        .rename(&rp("/alpha/docs"), &rp("/alpha/archive"))
}

#[test]
fn a_denied_object_move_is_not_retried_as_a_folder() {
    let mut fs = S3RemoteFs::from_client(build_test_client(vec![
        error_event(404),
        error_event(403),
        ok_event(),
    ]));
    let denied = fs.rename(&rp("/alpha/note.txt"), &rp("/alpha/moved.txt"));
    assert!(matches!(denied, Err(RemoteError::Failed(_))), "{denied:?}");
}

#[test]
fn an_occupied_destination_folder_is_never_merged() {
    let result = rename_docs(vec![
        replay_event(&listing(&["docs/a"], None)),
        replay_event(&listing(&["archive/b"], None)),
    ]);
    assert_eq!(
        result,
        Err(RemoteError::AlreadyExists(rp("/alpha/archive")))
    );
}

#[test]
fn every_page_is_moved_and_keys_outside_the_folder_are_left_alone() {
    // Two moves need exactly four replies; touching `other` would exhaust them and fail.
    let result = rename_docs(vec![
        replay_event(&listing(&["docs/a", "other"], Some("page-2"))),
        replay_event(&listing(&["docs/b"], None)),
        replay_event(EMPTY_OBJECTS_XML),
        ok_event(),
        ok_event(),
        ok_event(),
        ok_event(),
    ]);
    assert_eq!(result, Ok(()));
}

#[test]
fn a_denied_or_endless_listing_moves_nothing() {
    assert_eq!(
        rename_docs(vec![error_event(403)]),
        Err(RemoteError::Failed("failed to list S3 folder contents"))
    );
    let pages = (0..100)
        .map(|page| replay_event(&listing(&["docs/a"], Some(&format!("page-{page}")))))
        .collect();
    assert_eq!(
        rename_docs(pages),
        Err(RemoteError::Failed("S3 folder exceeds rename page limit"))
    );
}
