//! Purpose: The bookmark file: read it whole or fail, replace it atomically.

use crate::tools::system::dirs_home;
use crate::McpError;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

#[cfg(test)]
mod tests;

pub(super) type Bookmarks = serde_json::Map<String, serde_json::Value>;

/// Bookmarks storage path: ~/.ffm/bookmarks.json
fn bookmarks_path() -> Option<PathBuf> {
    dirs_home().map(|h| h.join(".ffm").join("bookmarks.json"))
}

/// The stored bookmarks; none only when there is no file to hold them. A file
/// that cannot be read or parsed is an error: treating it as empty would let
/// the next write destroy it.
pub(super) fn load_bookmarks() -> Result<Bookmarks, McpError> {
    bookmarks_path().map_or_else(
        || Ok(Bookmarks::new()),
        |path| load_from(&path).map_err(|err| failed(format!("failed to read bookmarks: {err}"))),
    )
}

fn load_from(path: &Path) -> Result<Bookmarks, String> {
    let damaged = |reason: String| format!("cannot use {}: {reason}", path.display());
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| damaged(e.to_string())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Bookmarks::new()),
        Err(error) => Err(damaged(error.to_string())),
    }
}

/// Apply `change` to the stored bookmarks and write them back. Nothing is
/// written when the file cannot be read or `change` refuses.
pub(super) fn modify(
    change: impl FnOnce(&mut Bookmarks) -> Result<(), McpError>,
) -> Result<(), McpError> {
    let path = bookmarks_path().ok_or_else(|| failed("cannot determine home directory"))?;
    modify_bookmarks(&path, change)
}

fn modify_bookmarks(
    path: &Path,
    change: impl FnOnce(&mut Bookmarks) -> Result<(), McpError>,
) -> Result<(), McpError> {
    let mut bookmarks = load_from(path).map_err(failed)?;
    change(&mut bookmarks)?;
    save_to(path, &bookmarks).map_err(failed)
}

fn failed(reason: impl Into<String>) -> McpError {
    McpError::internal_error(reason.into(), None)
}

#[cfg(test)]
pub(super) fn save_bookmarks(bookmarks: &Bookmarks) -> Result<(), String> {
    let path = bookmarks_path().ok_or("cannot determine home directory")?;
    save_to(&path, bookmarks)
}

fn save_to(path: &Path, bookmarks: &Bookmarks) -> Result<(), String> {
    fs::create_dir_all(path.with_file_name("")).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(bookmarks).map_err(|e| e.to_string())?;
    if fs::symlink_metadata(path).is_ok() {
        crate::fsops::write_replaced(path, json.as_bytes()).map_err(|e| e.to_string())
    } else {
        write_new_bookmark_file(path, json.as_bytes())
    }
}

pub(super) fn write_new_bookmark_file(path: &Path, json: &[u8]) -> Result<(), String> {
    create_bookmark_file(path, |file| io::Write::write_all(file, json))
}

/// Fill a temporary file, then give it the name — never over an existing one.
/// A write that fails half-way leaves nothing behind.
fn create_bookmark_file(
    path: &Path,
    fill: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> Result<(), String> {
    let folder = path.parent().ok_or("bookmark path has no folder")?;
    let mut temp = NamedTempFile::new_in(folder).map_err(|e| e.to_string())?;
    fill(temp.as_file_mut()).map_err(|e| e.to_string())?;
    temp.persist_noclobber(path)
        .map(|_file| ())
        .map_err(|e| e.error.to_string())
}
