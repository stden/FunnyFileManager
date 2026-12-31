//! Purpose: Streaming and listing helpers backing `S3RemoteFs`.

use std::io::{Read, Write};

use crate::remote::RemoteError;
use crate::values::entry::{DirEntry, EntryKind, Modified};
use aws_sdk_s3::operation::head_object::HeadObjectOutput;

use super::super::{body::read_limited, S3Client};

const MAX_S3_OBJECT_BYTES: u64 = 100 * 1024 * 1024;
const TOO_LARGE: RemoteError =
    RemoteError::InvalidInput("S3 object exceeds 100 MiB download limit");

pub(super) fn list_buckets(client: &S3Client) -> Result<Vec<DirEntry>, RemoteError> {
    Ok(client
        .list_buckets()?
        .into_iter()
        .filter(|bucket| !bucket.name.is_empty() && !bucket.name.contains('/'))
        .map(|bucket| DirEntry {
            name: bucket.name,
            kind: EntryKind::Directory,
            links: 1,
            ..DirEntry::default()
        })
        .collect())
}

pub(super) fn list_folder(
    client: &S3Client,
    bucket: &str,
    prefix: &str,
) -> Result<Vec<DirEntry>, RemoteError> {
    Ok(client
        .list_objects(bucket, prefix)?
        .into_iter()
        .map(|obj| DirEntry {
            name: obj.key,
            kind: obj.kind,
            size: obj.size,
            allocated: obj.size,
            modified: obj.last_modified.map_or(Modified::UNKNOWN, Modified::new),
            links: 1,
            ..DirEntry::default()
        })
        .collect())
}

pub(super) fn download_stream(
    client: &S3Client,
    bucket: &str,
    key: &str,
    output: &mut dyn Write,
) -> Result<u64, RemoteError> {
    let bytes = client
        .runtime
        .block_on(fetch_object_bytes(&client.client, bucket, key))?;
    output.write_all(&bytes)?;
    output.flush()?;
    Ok(u64::try_from(bytes.len()).unwrap_or(u64::MAX))
}

async fn fetch_object_bytes(
    sdk: &aws_sdk_s3::Client,
    bucket: &str,
    key: &str,
) -> Result<Vec<u8>, RemoteError> {
    let resp = sdk
        .get_object()
        .bucket(bucket)
        .key(key)
        .send()
        .await
        .map_err(|_err| RemoteError::Failed("S3 download failed"))?;
    if let Some(len) = resp.content_length() {
        check_download_size(u64::try_from(len).unwrap_or(u64::MAX))?;
    }
    read_limited(resp.body, MAX_S3_OBJECT_BYTES)
        .await
        .map_err(|_err| RemoteError::Failed("S3 response stream failed"))?
        .ok_or(TOO_LARGE)
}

fn check_download_size(len: u64) -> Result<(), RemoteError> {
    if len > MAX_S3_OBJECT_BYTES {
        return Err(TOO_LARGE);
    }
    Ok(())
}

pub(super) fn upload_stream(
    client: &S3Client,
    bucket: &str,
    key: &str,
    input: &mut dyn Read,
) -> Result<u64, RemoteError> {
    let mut bytes = Vec::new();
    let read = input
        .take(MAX_S3_OBJECT_BYTES + 1)
        .read_to_end(&mut bytes)?;
    let len = u64::try_from(read).unwrap_or(u64::MAX);
    if len > MAX_S3_OBJECT_BYTES {
        return Err(RemoteError::InvalidInput(
            "file exceeds 100 MiB S3 upload limit",
        ));
    }
    put_bytes(client, bucket, key, bytes)?;
    Ok(len)
}

pub(super) fn create_folder(client: &S3Client, bucket: &str, key: &str) -> Result<(), RemoteError> {
    put_bytes(client, bucket, &folder_marker(key), Vec::new())
}

pub(super) fn folder_marker(key: &str) -> String {
    format!("{}/", key.trim_end_matches('/'))
}

fn put_bytes(
    client: &S3Client,
    bucket: &str,
    key: &str,
    bytes: Vec<u8>,
) -> Result<(), RemoteError> {
    client.runtime.block_on(async {
        client
            .client
            .put_object()
            .bucket(bucket)
            .key(key)
            .body(bytes.into())
            .send()
            .await
            .map_err(|_err| RemoteError::Failed("S3 upload failed"))?;
        Ok(())
    })
}

pub(super) fn object_exists(
    client: &S3Client,
    bucket: &str,
    key: &str,
) -> Result<bool, RemoteError> {
    Ok(head_object(client, bucket, key)?.is_some())
}

/// `HeadObject`: `None` when there is no object at `key`.
pub(super) fn head_object(
    client: &S3Client,
    bucket: &str,
    key: &str,
) -> Result<Option<HeadObjectOutput>, RemoteError> {
    client.runtime.block_on(async {
        match client
            .client
            .head_object()
            .bucket(bucket)
            .key(key)
            .send()
            .await
        {
            Ok(head) => Ok(Some(head)),
            Err(aws_sdk_s3::error::SdkError::ServiceError(se))
                if se.err().is_not_found() || se.raw().status().as_u16() == 404 =>
            {
                Ok(None)
            }
            Err(_) => Err(RemoteError::Failed(
                "failed to inspect destination S3 object",
            )),
        }
    })
}

pub(super) fn move_object(
    client: &S3Client,
    src_bucket: &str,
    src_key: &str,
    dst_bucket: &str,
    dst_key: &str,
) -> Result<(), RemoteError> {
    client.copy_object(src_bucket, src_key, dst_bucket, dst_key)?;
    client.delete_object(src_bucket, src_key)?;
    Ok(())
}

#[cfg(test)]
mod tests;
