//! Purpose: Record what happened to each file and report it.

use super::{json_response, ReplaceParams, ReplaceRun};
use rmcp::model::CallToolResult;
use serde_json::json;
use std::path::Path;

pub(super) fn record_error(path: &Path, message: &str, run: &mut ReplaceRun) {
    run.errors
        .push(json!({ "path": path.display().to_string(), "error": message }));
}

pub(super) fn record_replacement(path: &Path, count: usize, run: &mut ReplaceRun) {
    run.total += count;
    run.changed.push(json!({
        "path": path.display().to_string(),
        "replacements": count,
    }));
}

pub(super) fn replacement_report(
    root: &Path,
    params: &ReplaceParams,
    run: &ReplaceRun,
) -> CallToolResult {
    let mut answer = json!({
        "root": root.display().to_string(),
        "find": params.find,
        "replace": params.replace,
        "dry_run": params.dry_run,
        "files_affected": run.changed.len(),
        "total_replacements": run.total,
        "files": run.changed,
        "errors": run.errors.len(),
        "error_details": run.errors,
    });
    run.gaps.report(&mut answer);
    json_response(&answer)
}
