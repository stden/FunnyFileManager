//! Purpose: Expose AWS S3 profiles, buckets, and objects through `crate::remote::RemoteFs`.

use std::io::{Read, Write};

use crate::remote::{stat_by_listing, RemoteError, RemoteFs, RemoteMetadata, UnixMode, WriteMode};
use crate::values::entry::DirEntry;
use crate::values::remote_path::RemotePath;

use super::S3Client;

mod ops;
mod rename;
mod stat;

enum S3Location<'a> {
    Root,
    Bucket(&'a str),
    Object { bucket: &'a str, key: &'a str },
}

fn parse_location(path: &RemotePath) -> S3Location<'_> {
    let trimmed = path.as_str().trim_start_matches('/');
    if trimmed.is_empty() {
        return S3Location::Root;
    }
    match trimmed.split_once('/') {
        Some((bucket, key)) => S3Location::Object { bucket, key },
        None => S3Location::Bucket(trimmed),
    }
}

fn parse_object<'a>(
    path: &'a RemotePath,
    unsupported: &'static str,
) -> Result<rename::ObjectTarget<'a>, RemoteError> {
    match parse_location(path) {
        S3Location::Object { bucket, key } => Ok(rename::ObjectTarget { bucket, key, path }),
        S3Location::Root | S3Location::Bucket(_) => Err(RemoteError::Unsupported(unsupported)),
    }
}

pub(super) struct S3RemoteFs {
    client: S3Client,
}

impl S3RemoteFs {
    pub(super) const fn from_client(client: S3Client) -> Self {
        Self { client }
    }
}

impl RemoteFs for S3RemoteFs {
    fn list(&mut self, dir: &RemotePath) -> Result<Vec<DirEntry>, RemoteError> {
        match parse_location(dir) {
            S3Location::Root => ops::list_buckets(&self.client),
            S3Location::Bucket(bucket) => ops::list_folder(&self.client, bucket, ""),
            S3Location::Object { bucket, key } => ops::list_folder(&self.client, bucket, key),
        }
    }

    fn stat(&mut self, path: &RemotePath) -> Result<RemoteMetadata, RemoteError> {
        match parse_location(path) {
            S3Location::Object { bucket, key } => stat::object(&self.client, bucket, key)?
                .ok_or_else(|| RemoteError::NotFound(path.clone())),
            S3Location::Root | S3Location::Bucket(_) => stat_by_listing(self, path),
        }
    }

    fn download(&mut self, path: &RemotePath, output: &mut dyn Write) -> Result<u64, RemoteError> {
        match parse_location(path) {
            S3Location::Object { bucket, key } => {
                ops::download_stream(&self.client, bucket, key, output)
            }
            S3Location::Root | S3Location::Bucket(_) => {
                Err(RemoteError::Unsupported("downloading an S3 bucket or root"))
            }
        }
    }

    fn upload(
        &mut self,
        path: &RemotePath,
        input: &mut dyn Read,
        mode: WriteMode,
    ) -> Result<u64, RemoteError> {
        let S3Location::Object { bucket, key } = parse_location(path) else {
            return Err(RemoteError::Unsupported("uploading outside an S3 bucket"));
        };
        if mode == WriteMode::CreateNew && ops::object_exists(&self.client, bucket, key)? {
            return Err(RemoteError::AlreadyExists(path.clone()));
        }
        ops::upload_stream(&self.client, bucket, key, input)
    }

    fn mkdir(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        match parse_location(path) {
            S3Location::Root => Err(RemoteError::AlreadyExists(path.clone())),
            S3Location::Bucket(_) => Err(RemoteError::Unsupported("creating S3 buckets")),
            S3Location::Object { bucket, key } => ops::create_folder(&self.client, bucket, key),
        }
    }

    fn remove_file(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        match parse_location(path) {
            S3Location::Object { bucket, key } => Ok(self.client.delete_object(bucket, key)?),
            S3Location::Root | S3Location::Bucket(_) => {
                Err(RemoteError::Unsupported("removing an S3 bucket as a file"))
            }
        }
    }

    fn rmdir(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        let S3Location::Object { bucket, key } = parse_location(path) else {
            return Err(RemoteError::Unsupported("removing an S3 bucket"));
        };
        if !self.client.list_objects(bucket, key)?.is_empty() {
            return Err(RemoteError::Failed("remote directory is not empty"));
        }
        Ok(self
            .client
            .delete_object(bucket, &ops::folder_marker(key))?)
    }

    fn validate_remove(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        match parse_location(path) {
            S3Location::Root | S3Location::Bucket(_) => {
                Err(RemoteError::Unsupported("removing an S3 bucket"))
            }
            S3Location::Object { .. } => Ok(()),
        }
    }

    fn rename(&mut self, from: &RemotePath, to: &RemotePath) -> Result<(), RemoteError> {
        let source = parse_object(from, "renaming S3 buckets or root")?;
        let destination = parse_object(to, "renaming S3 buckets or root")?;
        if ops::object_exists(&self.client, destination.bucket, destination.key)? {
            return Err(RemoteError::AlreadyExists(to.clone()));
        }
        ops::move_object(
            &self.client,
            source.bucket,
            source.key,
            destination.bucket,
            destination.key,
        )
        .or_else(|err| {
            let target = rename::FolderRename {
                source,
                destination,
            };
            rename::rename_folder(&self.client, &target, err)
        })
    }

    fn chmod(&mut self, _path: &RemotePath, _mode: UnixMode) -> Result<(), RemoteError> {
        // S3 objects do not carry POSIX permission bits; keep copies succeeding.
        Ok(())
    }

    fn replace_file(
        &mut self,
        temporary: &RemotePath,
        target: &RemotePath,
    ) -> Result<(), RemoteError> {
        let source = parse_object(temporary, "replacing S3 buckets or root")?;
        let dest = parse_object(target, "replacing S3 buckets or root")?;
        ops::move_object(
            &self.client,
            source.bucket,
            source.key,
            dest.bucket,
            dest.key,
        )
    }
}
