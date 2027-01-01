//! Purpose: BDD steps for batch dry-run previews and AWS S3 validation flows.

use crate::world::McpWorld;
use cucumber::when;
use serde_json::json;

fn resolved_paths(w: &McpWorld, names: &str) -> Vec<String> {
    names
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| w.resolve(s))
        .collect()
}

#[when(expr = "I dry-run batch copy {string} into {string}")]
async fn when_dry_batch_copy(w: &mut McpWorld, names: String, dest: String) {
    let args = json!({
        "paths": resolved_paths(w, &names),
        "destination": w.resolve(&dest),
        "dry_run": true
    });
    w.call_tool("batch_copy", args);
}

#[when(expr = "I dry-run batch move {string} into {string}")]
async fn when_dry_batch_move(w: &mut McpWorld, names: String, dest: String) {
    let args = json!({
        "paths": resolved_paths(w, &names),
        "destination": w.resolve(&dest),
        "dry_run": true
    });
    w.call_tool("batch_move", args);
}

#[when(expr = "I dry-run batch delete {string}")]
async fn when_dry_batch_delete(w: &mut McpWorld, names: String) {
    let args = json!({
        "paths": resolved_paths(w, &names),
        "dry_run": true
    });
    w.call_tool("batch_delete", args);
}

#[when(expr = "I try S3 list_objects with profile {string} and bucket {string}")]
async fn when_try_s3_list(w: &mut McpWorld, profile: String, bucket: String) {
    w.call_tool(
        "s3_list_objects",
        json!({"profile": profile, "bucket": bucket}),
    );
}

#[when(expr = "I try S3 download from profile {string} bucket {string} key {string} to {string}")]
async fn when_try_s3_download(
    w: &mut McpWorld,
    profile: String,
    bucket: String,
    key: String,
    local_path: String,
) {
    w.call_tool(
        "s3_download",
        json!({
            "profile": profile,
            "bucket": bucket,
            "key": key,
            "local_path": local_path
        }),
    );
}

#[when(expr = "I try S3 upload local {string} with profile {string} bucket {string} key {string}")]
async fn when_try_s3_upload(
    w: &mut McpWorld,
    local_path: String,
    profile: String,
    bucket: String,
    key: String,
) {
    w.call_tool(
        "s3_upload",
        json!({
            "profile": profile,
            "bucket": bucket,
            "key": key,
            "local_path": local_path
        }),
    );
}
