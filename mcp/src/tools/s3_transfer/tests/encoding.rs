//! Purpose: The copy source is sent percent-encoded, so any key can be copied.

use super::*;

#[test]
fn the_copy_source_is_percent_encoded() {
    assert_eq!(
        copy_source("bucket", "dir/a b+c%?#é.txt"),
        "bucket/dir/a%20b%2Bc%25%3F%23%C3%A9.txt"
    );
    assert!(valid_copy_source("bucket", "what?#100%.txt"));
}
