//! Purpose: a listing longer than the page limit must not pass for a whole one.

use super::*;

fn page(index: usize, truncated: bool) -> ReplayEvent {
    replay_event(&format!(
        r#"<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Name>b</Name><IsTruncated>{truncated}</IsTruncated><NextContinuationToken>t{index}</NextContinuationToken><Contents><Key>f{index}.txt</Key><Size>1</Size></Contents></ListBucketResult>"#
    ))
}

#[test]
fn a_listing_cut_off_by_the_page_limit_is_an_error() {
    let client = build_test_client((0..100).map(|index| page(index, true)).collect());
    let outcome = client.list_objects("b", "").map(|objects| objects.len());
    let error = outcome.expect_err("an incomplete listing was returned as complete");
    assert!(error.to_string().contains("incomplete"), "{error}");
}

#[test]
fn a_listing_that_ends_on_the_last_allowed_page_is_whole() -> io::Result<()> {
    let client = build_test_client((0..100).map(|index| page(index, index < 99)).collect());
    assert_eq!(client.list_objects("b", "")?.len(), 100);
    Ok(())
}
