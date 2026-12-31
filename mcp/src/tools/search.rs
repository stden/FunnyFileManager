//! Purpose: Finding entries by name, file contents by text, and drawing a
//! directory tree.

use super::{default_max_results, json_response};
use crate::{content_search, FfmServer};
use ffm_mcp::tree_walk::render_directory_tree_with_gaps;
use rmcp::{
    handler::server::wrapper::Parameters, model::CallToolResult, tool, tool_router,
    ErrorData as McpError,
};
use serde::Deserialize;
use serde_json::json;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchParams {
    /// Root directory to search in
    pub path: String,
    /// Name pattern to match (case-insensitive substring)
    pub pattern: String,
    /// Maximum results to return (default: 100)
    #[serde(default = "default_max_results")]
    pub max_results: usize,
    /// Only return files
    #[serde(default)]
    pub files_only: bool,
    /// Only return directories
    #[serde(default)]
    pub dirs_only: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct TreeParams {
    /// Root directory
    pub path: String,
    /// Max depth (default: 3)
    #[serde(default = "default_depth")]
    pub depth: usize,
}

fn default_depth() -> usize {
    3
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GrepParams {
    /// Directory to search in
    pub path: String,
    /// Text pattern to search for (case-insensitive)
    pub pattern: String,
    /// File extension filter (e.g. "rs", "txt")
    #[serde(default)]
    pub extension: Option<String>,
    /// Maximum results (default: 50)
    #[serde(default = "default_grep_max")]
    pub max_results: usize,
}

fn default_grep_max() -> usize {
    50
}

#[tool_router(router = search_tools, vis = "pub(super)")]
impl FfmServer {
    /// Search for files/directories matching a pattern within a directory tree.
    #[tool(
        description = "Search for files/directories matching a name pattern within a directory tree."
    )]
    pub(crate) fn search(
        &self,
        Parameters(params): Parameters<SearchParams>,
    ) -> Result<CallToolResult, McpError> {
        let path = self.safe_dir(&params.path)?;
        let pattern_lower = params.pattern.to_lowercase();
        let mut scan = SearchScan {
            prepared: content_search::PreparedPattern::new(&pattern_lower),
            lower_buf: String::new(),
            files_only: params.files_only,
            dirs_only: params.dirs_only,
            max: params.max_results,
        };
        let mut results = Vec::new();
        let mut visited = 0usize;

        search_recursive(&path, &mut scan, &mut results, &mut visited);

        let result = json!({
            "pattern": params.pattern,
            "root": path.display().to_string(),
            "count": results.len(),
            "results": results,
        });
        Ok(json_response(&result))
    }

    /// Search file contents for a text pattern (like grep).
    #[tool(
        description = "Search file contents for a text pattern (case-insensitive grep). Returns matching lines with file paths and line numbers. At most 1000 matches and 2000 characters per line; 'truncated' and 'skipped_errors' say when the answer is partial."
    )]
    pub(crate) fn grep(
        &self,
        Parameters(params): Parameters<GrepParams>,
    ) -> Result<CallToolResult, McpError> {
        content_search::grep(self, &params)
    }

    /// Show directory tree structure up to a given depth.
    #[tool(description = "Show directory tree structure up to a given depth.")]
    pub(crate) fn tree(
        &self,
        Parameters(params): Parameters<TreeParams>,
    ) -> Result<CallToolResult, McpError> {
        let path = self.safe_dir(&params.path)?;

        let (tree, gaps) = render_directory_tree_with_gaps(&path, params.depth);

        let mut result = json!({
            "path": path.display().to_string(),
            "depth": params.depth,
            "tree": tree,
        });
        gaps.report(&mut result);
        Ok(json_response(&result))
    }
}

struct SearchScan {
    prepared: content_search::PreparedPattern,
    lower_buf: String,
    files_only: bool,
    dirs_only: bool,
    max: usize,
}

#[cfg(test)]
mod tests;

fn search_recursive(
    dir: &Path,
    scan: &mut SearchScan,
    results: &mut Vec<serde_json::Value>,
    visited: &mut usize,
) {
    if results.len() >= scan.max || *visited >= crate::walk::WALK_BUDGET {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if results.len() >= scan.max || *visited >= crate::walk::WALK_BUDGET {
            return;
        }
        *visited += 1;
        visit_search_entry(&entry, scan, results, visited);
    }
}

fn visit_search_entry(
    entry: &fs::DirEntry,
    scan: &mut SearchScan,
    results: &mut Vec<serde_json::Value>,
    visited: &mut usize,
) {
    let Some(file_type) = crate::walk::walkable_type(entry) else {
        return;
    };
    let is_dir = file_type.is_dir();
    let include = (!scan.files_only || !is_dir) && (!scan.dirs_only || is_dir);
    let raw_name = entry.file_name();
    let name = raw_name.to_string_lossy();
    let matched = include && scan.prepared.matches(&name, &mut scan.lower_buf);
    if !matched && !is_dir {
        return;
    }
    let entry_path = entry.path();
    if matched {
        results.push(json!({
            "path": entry_path.display().to_string(),
            "name": name.as_ref(),
            "type": if is_dir { "dir" } else { "file" },
        }));
    }
    if is_dir {
        search_recursive(&entry_path, scan, results, visited);
    }
}
