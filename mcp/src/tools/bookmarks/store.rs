//! Persistence helpers for `~/.ffm/bookmarks.json`.

use crate::fsops::{read_optional_string, save_store_file};
use rmcp::ErrorData as McpError;
use serde_json::{Map, Value};
use std::path::PathBuf;

/// Bookmarks storage path: ~/.ffm/bookmarks.json
pub(super) fn bookmarks_path() -> Option<PathBuf> {
    crate::tools::system::dirs_home().map(|h| h.join(".ffm").join("bookmarks.json"))
}

pub(super) fn load_bookmarks() -> Result<Map<String, Value>, McpError> {
    let Some(path) = bookmarks_path() else {
        return Ok(Map::new());
    };
    let Some(text) = read_optional_string(&path).map_err(|err| {
        McpError::internal_error(format!("failed to read bookmarks: {err}"), None)
    })?
    else {
        return Ok(Map::new());
    };
    serde_json::from_str(&text)
        .map_err(|err| McpError::internal_error(format!("corrupt bookmarks store: {err}"), None))
}

pub(super) fn save_bookmarks(bookmarks: &Map<String, Value>) -> Result<(), String> {
    let path = bookmarks_path().ok_or("cannot determine home directory")?;
    let json = serde_json::to_string_pretty(bookmarks).map_err(|e| e.to_string())?;
    save_store_file(&path, json.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
pub(super) fn write_new_bookmark_file(path: &std::path::Path, json: &[u8]) -> Result<(), String> {
    crate::fsops::write_new_file(path, json).map_err(|e| e.to_string())
}
