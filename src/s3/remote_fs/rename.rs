//! Purpose: Recursive folder prefix rename for `S3RemoteFs`.

use super::super::pages::{continuation, folder_prefix};
use super::super::S3Client;
use super::ops::{move_object, object_exists};
use crate::remote::RemoteError;
use crate::values::remote_path::RemotePath;

const MAX_RENAME_PAGES: usize = 100;

pub(super) struct ObjectTarget<'a> {
    pub bucket: &'a str,
    pub key: &'a str,
    pub path: &'a RemotePath,
}

pub(super) struct FolderRename<'a> {
    pub source: ObjectTarget<'a>,
    pub destination: ObjectTarget<'a>,
}

struct FolderPrefix(String);

impl FolderPrefix {
    fn from_key(key: &str) -> Self {
        Self(folder_prefix(key))
    }

    fn as_str(&self) -> &str {
        &self.0
    }

    fn is_within(&self, parent: &Self) -> bool {
        self.0.starts_with(&parent.0)
    }

    fn retarget(&self, old_key: &str, destination: &Self) -> Option<String> {
        old_key
            .strip_prefix(self.as_str())
            .map(|suffix| format!("{}{suffix}", destination.as_str()))
    }
}

pub(super) fn rename_folder(
    client: &S3Client,
    target: &FolderRename<'_>,
    move_err: RemoteError,
) -> Result<(), RemoteError> {
    if object_exists(client, target.source.bucket, target.source.key)? {
        return Err(move_err);
    }
    let src_prefix = FolderPrefix::from_key(target.source.key);
    let dst_prefix = FolderPrefix::from_key(target.destination.key);
    if target.source.bucket == target.destination.bucket && dst_prefix.is_within(&src_prefix) {
        return Err(RemoteError::InvalidInput("cannot move folder into itself"));
    }
    let keys = list_all_keys(client, target.source.bucket, src_prefix.as_str())?;
    if keys.is_empty() {
        return Err(RemoteError::NotFound(target.source.path.clone()));
    }
    if !list_all_keys(client, target.destination.bucket, dst_prefix.as_str())?.is_empty() {
        return Err(RemoteError::AlreadyExists(target.destination.path.clone()));
    }
    move_prefix_keys(client, target, &src_prefix, &dst_prefix, &keys)
}

fn move_prefix_keys(
    client: &S3Client,
    target: &FolderRename<'_>,
    src_prefix: &FolderPrefix,
    dst_prefix: &FolderPrefix,
    keys: &[String],
) -> Result<(), RemoteError> {
    for old_key in keys {
        let Some(new_key) = src_prefix.retarget(old_key, dst_prefix) else {
            continue;
        };
        move_object(
            client,
            target.source.bucket,
            old_key,
            target.destination.bucket,
            &new_key,
        )?;
    }
    Ok(())
}

fn list_all_keys(
    client: &S3Client,
    bucket: &str,
    prefix: &str,
) -> Result<Vec<String>, RemoteError> {
    client.runtime.block_on(async {
        let mut keys = Vec::new();
        let mut token = None;
        for _ in 0..MAX_RENAME_PAGES {
            let page = fetch_raw_page(&client.client, bucket, prefix, token.as_deref()).await?;
            keys.extend(
                page.contents()
                    .iter()
                    .filter_map(|obj| obj.key().map(ToOwned::to_owned)),
            );
            token = continuation(&page, token.as_deref());
            if token.is_none() {
                return Ok(keys);
            }
        }
        Err(RemoteError::Failed("S3 folder exceeds rename page limit"))
    })
}

async fn fetch_raw_page(
    client: &aws_sdk_s3::Client,
    bucket: &str,
    prefix: &str,
    token: Option<&str>,
) -> Result<aws_sdk_s3::operation::list_objects_v2::ListObjectsV2Output, RemoteError> {
    let mut request = client.list_objects_v2().bucket(bucket).prefix(prefix);
    if let Some(token) = token {
        request = request.continuation_token(token);
    }
    request
        .send()
        .await
        .map_err(|_err| RemoteError::Failed("failed to list S3 folder contents"))
}
