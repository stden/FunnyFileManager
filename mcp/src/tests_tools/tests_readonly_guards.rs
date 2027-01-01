//! Read-only server mode must block every mutating MCP tool before touching the filesystem.

use super::{tool_json, Parameters, TempDir};
use crate::FfmServer;
use rmcp::model::ErrorCode;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

fn params<T: DeserializeOwned>(value: Value) -> Parameters<T> {
    Parameters(serde_json::from_value(value).expect("params"))
}

fn assert_ro(result: Result<rmcp::model::CallToolResult, rmcp::ErrorData>, name: &str) {
    let error = result.err().unwrap_or_else(|| panic!("{name} must fail"));
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS, "{name}: {error}");
    assert!(
        error.message.contains("read-only"),
        "{name}: {}",
        error.message
    );
}

fn ro_server() -> (TempDir, FfmServer) {
    let dir = TempDir::new().expect("temp dir");
    let root = dir.path().canonicalize().expect("canonicalize");
    let server = FfmServer::with_config(
        root,
        crate::WriteAccess::ReadOnly,
        crate::KdbxAccess::Disabled,
    );
    (dir, server)
}

#[test]
fn readonly_blocks_transfer_tools() {
    let (_dir, server) = ro_server();
    assert_ro(
        server.copy(params(json!({"source": "a", "destination": "b"}))),
        "copy",
    );
    assert_ro(
        server.move_rename(params(json!({"source": "a", "destination": "b"}))),
        "move",
    );
    assert_ro(
        server.delete(params(json!({"path": "a", "recursive": false}))),
        "delete",
    );
    assert_ro(
        server.batch_copy(params(json!({"paths": ["a"], "destination": "d"}))),
        "batch_copy",
    );
    assert_ro(
        server.batch_move(params(json!({"paths": ["a"], "destination": "d"}))),
        "batch_move",
    );
    assert_ro(
        server.batch_delete(params(json!({"paths": ["a"]}))),
        "batch_delete",
    );
}

#[test]
fn readonly_blocks_writing_and_symlink_tools() {
    let (_dir, server) = ro_server();
    assert_ro(
        server.create_file(params(json!({"path": "a", "content": "x"}))),
        "create_file",
    );
    assert_ro(
        server.write_file(params(json!({"path": "a", "content": "x"}))),
        "write_file",
    );
    assert_ro(
        server.append_file(params(json!({"path": "a", "content": "x"}))),
        "append_file",
    );
    assert_ro(
        server.create_directory(params(json!({"path": "sub"}))),
        "create_directory",
    );
    assert_ro(
        server.create_symlink(params(json!({"link": "lnk", "target": "."}))),
        "symlink",
    );
    assert_ro(
        server.permissions(params(json!({"path": ".", "readonly": true}))),
        "permissions",
    );
}

#[test]
fn readonly_blocks_bookmarks_and_mutating_patterns_while_allowing_dry_runs() {
    let (_dir, server) = ro_server();
    assert_ro(
        server.set_bookmark(params(json!({"name": "h", "path": "."}))),
        "set_bookmark",
    );
    assert_ro(
        server.delete_bookmark(params(json!({"name": "h"}))),
        "delete_bookmark",
    );
    let rep_args = json!({"path": ".", "find": "a", "replace": "b", "dry_run": false});
    assert_ro(server.replace(params(rep_args)), "replace");
    let del_args = json!({"path": ".", "pattern": "*.tmp", "dry_run": false});
    assert_ro(
        server.delete_by_pattern(params(del_args)),
        "delete_by_pattern",
    );
    let dry_rep = server
        .replace(params(
            json!({"path": ".", "find": "x", "replace": "y", "dry_run": true}),
        ))
        .expect("dry_run replace");
    assert_eq!(tool_json(&dry_rep)["dry_run"], true);
    let dry_del = server
        .delete_by_pattern(params(
            json!({"path": ".", "pattern": "*.tmp", "dry_run": true}),
        ))
        .expect("dry_run delete_by_pattern");
    assert_eq!(tool_json(&dry_del)["dry_run"], true);
}
