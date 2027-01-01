//! Purpose: Shared batch loop and JSON report builders for live and `dry_run` batch tools.

use crate::tools::json_response;
use rmcp::model::CallToolResult;
use serde_json::json;
use std::path::Path;

pub(super) fn transfer_report(
    dest: &Path,
    paths: &[String],
    label: &str,
    total_label: &str,
    dry_run: bool,
    mut run_one: impl FnMut(&str) -> Result<(String, Option<String>), String>,
) -> CallToolResult {
    let mut succeeded = Vec::new();
    let mut errors = Vec::new();
    for src_path in paths {
        match run_one(src_path) {
            Ok((name, warning)) => {
                succeeded.push(name);
                if let Some(error) = warning {
                    errors.push(json!({"path": src_path, "error": error}));
                }
            }
            Err(error) => errors.push(json!({"path": src_path, "error": error})),
        }
    }
    let result = json!({
        "destination": dest.display().to_string(),
        label: succeeded,
        "errors": errors,
        total_label: succeeded.len(),
        "total_errors": errors.len(),
        "dry_run": dry_run,
    });
    json_response(&result)
}

pub(super) fn delete_report(
    paths: &[String],
    dry_run: bool,
    mut run_one: impl FnMut(&str) -> Result<String, String>,
) -> CallToolResult {
    let mut deleted = Vec::new();
    let mut errors = Vec::new();
    for src_path in paths {
        match run_one(src_path) {
            Ok(path) => deleted.push(path),
            Err(error) => errors.push(json!({"path": src_path, "error": error})),
        }
    }
    let result = json!({
        "deleted": deleted,
        "errors": errors,
        "total_deleted": deleted.len(),
        "total_errors": errors.len(),
        "dry_run": dry_run,
    });
    json_response(&result)
}
