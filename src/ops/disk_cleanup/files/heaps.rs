//! Purpose: The `*.hprof` files directly inside a cleanup candidate's folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::models::FileSize;

pub(super) struct HeapDump {
    pub(super) path: PathBuf,
    pub(super) size: FileSize,
}

pub(super) fn list(path: &Path) -> io::Result<Vec<HeapDump>> {
    fs::read_dir(path)?
        .map(|entry| heap_dump(&entry?))
        .filter_map(Result::transpose)
        .collect()
}

#[expect(
    clippy::filetype_is_file,
    reason = "a heap dump is a regular file; a pipe or device named `.hprof` is not one"
)]
fn heap_dump(entry: &fs::DirEntry) -> io::Result<Option<HeapDump>> {
    if !entry.file_name().to_string_lossy().ends_with(".hprof") || !entry.file_type()?.is_file() {
        return Ok(None);
    }
    Ok(Some(HeapDump {
        path: entry.path(),
        size: FileSize::from_bytes(entry.metadata()?.len()),
    }))
}
