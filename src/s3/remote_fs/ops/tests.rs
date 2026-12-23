//! S3 fetches accept an object exactly at the download limit.
use super::*;

#[test]
fn the_download_limit_is_inclusive() {
    assert!(check_download_size(MAX_S3_OBJECT_BYTES).is_ok());
    assert!(check_download_size(MAX_S3_OBJECT_BYTES + 1).is_err());
}
