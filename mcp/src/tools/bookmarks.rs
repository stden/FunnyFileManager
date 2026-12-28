//! Purpose: Named bookmarks for directories, kept in `~/.ffm/bookmarks.json`.

use super::json_response;
use crate::FfmServer;
use rmcp::{
    handler::server::wrapper::Parameters, model::CallToolResult, tool, tool_router,
    ErrorData as McpError,
};
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

mod store;
#[cfg(test)]
use store::write_new_bookmark_file;
use store::{load_bookmarks, save_bookmarks};

#[cfg(test)]
mod tests;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BookmarkParams {
    /// Bookmark name/key
    pub name: String,
    /// Path to bookmark (required for `set_bookmark`)
    #[serde(default)]
    pub path: Option<String>,
}

#[tool_router(router = bookmark_tools, vis = "pub(super)")]
impl FfmServer {
    /// Save a directory path as a named bookmark.
    #[tool(description = "Save a directory path as a named bookmark for quick navigation.")]
    pub(crate) fn set_bookmark(
        &self,
        Parameters(params): Parameters<BookmarkParams>,
    ) -> Result<CallToolResult, McpError> {
        self.require_readwrite()?;
        if params.name.is_empty()
            || params.name.len() > 256
            || params.name.chars().any(char::is_control)
        {
            return Err(McpError::invalid_params("invalid bookmark name", None));
        }

        let path_str = params
            .path
            .as_deref()
            .ok_or_else(|| McpError::invalid_params("path is required for set_bookmark", None))?;
        let path = self.safe_dir(path_str)?;

        let mut bookmarks = load_bookmarks()?;
        if let Some(existing) = bookmarks.get(&params.name) {
            let existing_str = existing.as_str().unwrap_or("");
            self.confine_bookmark_path(existing_str)?;
        } else if bookmarks.len() >= 1000 {
            return Err(McpError::invalid_params(
                "maximum of 1000 bookmarks reached",
                None,
            ));
        }
        bookmarks.insert(params.name.clone(), json!(path.display().to_string()));
        save_bookmarks(&bookmarks).map_err(|e| McpError::internal_error(e, None))?;

        let result = json!({
            "bookmark": params.name,
            "path": path.display().to_string(),
        });
        Ok(json_response(&result))
    }

    /// Get the path for a named bookmark.
    #[tool(description = "Get the saved path for a named bookmark.")]
    pub(crate) fn get_bookmark(
        &self,
        Parameters(params): Parameters<BookmarkParams>,
    ) -> Result<CallToolResult, McpError> {
        let bookmarks = load_bookmarks()?;
        match bookmarks.get(&params.name) {
            Some(path) => {
                let path_str = path.as_str().unwrap_or("");
                let resolved = self.confine_bookmark_path(path_str)?;
                let result = json!({
                    "bookmark": params.name,
                    "path": path,
                    "exists": resolved.exists(),
                });
                Ok(json_response(&result))
            }
            None => Err(McpError::invalid_params(
                format!("bookmark not found: {}", params.name),
                None,
            )),
        }
    }

    /// List all saved bookmarks.
    #[tool(description = "List all saved bookmarks with their paths.")]
    pub(crate) fn list_bookmarks(&self) -> Result<CallToolResult, McpError> {
        let bookmarks = load_bookmarks()?;
        let entries = self.visible_bookmarks(&bookmarks);

        let result = json!({
            "count": entries.len(),
            "bookmarks": entries,
        });
        Ok(json_response(&result))
    }

    /// Delete a named bookmark.
    #[tool(description = "Delete a named bookmark.")]
    pub(crate) fn delete_bookmark(
        &self,
        Parameters(params): Parameters<BookmarkParams>,
    ) -> Result<CallToolResult, McpError> {
        self.require_readwrite()?;
        let mut bookmarks = load_bookmarks()?;
        self.remove_confined_bookmark(&mut bookmarks, &params.name)?;
        save_bookmarks(&bookmarks).map_err(|e| McpError::internal_error(e, None))?;

        let result = json!({ "deleted_bookmark": params.name });
        Ok(json_response(&result))
    }

    pub(crate) fn visible_bookmarks(
        &self,
        bookmarks: &serde_json::Map<String, serde_json::Value>,
    ) -> Vec<serde_json::Value> {
        bookmarks
            .iter()
            .filter_map(|(name, path)| {
                let path_str = path.as_str()?;
                let resolved = self.safe_path_create(path_str).ok()?;
                Some(json!({
                    "name": name,
                    "path": path,
                    "exists": resolved.exists(),
                }))
            })
            .collect()
    }

    pub(crate) fn remove_confined_bookmark(
        &self,
        bookmarks: &mut serde_json::Map<String, serde_json::Value>,
        name: &str,
    ) -> Result<(), McpError> {
        let Some(stored) = bookmarks.get(name) else {
            return Err(McpError::invalid_params(
                format!("bookmark not found: {name}"),
                None,
            ));
        };
        let path_str = stored.as_str().unwrap_or("");
        self.confine_bookmark_path(path_str)?;
        bookmarks.remove(name);
        Ok(())
    }

    fn confine_bookmark_path(&self, raw: &str) -> Result<PathBuf, McpError> {
        self.safe_path_create(raw).map_err(|_err| {
            McpError::invalid_params("bookmark points outside the allowed root", None)
        })
    }
}
