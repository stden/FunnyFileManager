//! Purpose: metadata of one S3 path from requests about that key alone, so
//! that a transfer does not enumerate the parent prefix.

use crate::remote::{RemoteError, RemoteMetadata};
use crate::values::entry::{EntryKind, FileSize, Modified};

use super::super::{listing::instant_of, S3Client};
use super::ops;

/// The folder is asked about first: a folder and an object may share a name,
/// and the listing shows — and so a removal means — the folder first.
pub(super) fn object(
    client: &S3Client,
    bucket: &str,
    key: &str,
) -> Result<Option<RemoteMetadata>, RemoteError> {
    if has_keys_under(client, bucket, &ops::folder_marker(key))? {
        return Ok(Some(facts(EntryKind::Directory, 0, Modified::UNKNOWN)));
    }
    Ok(ops::head_object(client, bucket, key)?.map(|head| {
        let size = u64::try_from(head.content_length().unwrap_or(0)).unwrap_or(0);
        let modified = head
            .last_modified()
            .and_then(instant_of)
            .map_or(Modified::UNKNOWN, Modified::new);
        facts(EntryKind::File, size, modified)
    }))
}

const fn facts(kind: EntryKind, size: u64, modified: Modified) -> RemoteMetadata {
    RemoteMetadata {
        kind,
        size: FileSize::from_bytes(size),
        modified,
        mode: None,
    }
}

fn has_keys_under(client: &S3Client, bucket: &str, prefix: &str) -> Result<bool, RemoteError> {
    let request = client
        .client
        .list_objects_v2()
        .bucket(bucket)
        .prefix(prefix)
        .max_keys(1);
    let page = client
        .runtime
        .block_on(request.send())
        .map_err(|_error| RemoteError::Failed("failed to inspect an S3 folder"))?;
    Ok(!page.contents().is_empty())
}
