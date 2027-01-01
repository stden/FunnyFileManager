//! Purpose: Receive an object into a file without holding it in memory, and
//! replace an existing file only on request.

use super::internal_err;
use crate::conversions::saturating_u64;
use rmcp::ErrorData as McpError;
use std::{fs, io::Write as _, path::Path};
use tempfile::NamedTempFile;

/// A body that arrives piece by piece.
pub(super) trait Chunks {
    async fn next_chunk(&mut self) -> Option<Result<bytes::Bytes, String>>;
}

impl Chunks for aws_sdk_s3::primitives::ByteStream {
    async fn next_chunk(&mut self) -> Option<Result<bytes::Bytes, String>> {
        self.next()
            .await
            .map(|chunk| chunk.map_err(|e| e.to_string()))
    }
}

pub(super) fn destination_taken() -> McpError {
    McpError::invalid_params("destination exists; set overwrite=true to replace it", None)
}

/// Write `body` to `path` through a temporary file beside it, giving up as soon
/// as it passes `limit`. The name is claimed only once the whole body landed.
pub(super) async fn save_download(
    mut body: impl Chunks,
    path: &Path,
    overwrite: bool,
    limit: u64,
) -> Result<usize, McpError> {
    let mut temp = temporary_beside(path).map_err(internal_err)?;
    let mut size = 0_usize;
    while let Some(chunk) = body.next_chunk().await {
        let chunk = chunk.map_err(internal_err)?;
        size = size.saturating_add(chunk.len());
        if saturating_u64(size) > limit {
            return Err(McpError::invalid_params("Object too large", None));
        }
        temp.write_all(&chunk).map_err(internal_err)?;
    }
    publish(temp, path, overwrite)?;
    Ok(size)
}

fn temporary_beside(path: &Path) -> std::io::Result<NamedTempFile> {
    let folder = path
        .parent()
        .filter(|_| path.file_name().is_some())
        .ok_or_else(|| std::io::Error::other("destination has no file name"))?;
    fs::create_dir_all(folder)?;
    #[cfg_attr(not(unix), expect(unused_mut, reason = "only Unix sets a mode below"))]
    let mut builder = tempfile::Builder::new();
    // The mode a plain create would give, still subject to the umask.
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    builder.tempfile_in(folder)
}

fn publish(temp: NamedTempFile, path: &Path, overwrite: bool) -> Result<(), McpError> {
    let published = match fs::symlink_metadata(path) {
        Err(_) => temp.persist_noclobber(path),
        Ok(_) if !overwrite => return Err(destination_taken()),
        // Renaming over a link or a folder is not replacing a file.
        Ok(existing) if existing.is_dir() || existing.is_symlink() => {
            return Err(internal_err("destination is not a regular file"));
        }
        Ok(existing) => {
            temp.as_file()
                .set_permissions(existing.permissions())
                .map_err(internal_err)?;
            temp.persist(path)
        }
    };
    published.map(drop).map_err(|e| internal_err(e.error))
}
