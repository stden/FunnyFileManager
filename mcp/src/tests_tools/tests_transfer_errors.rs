//! Deterministic filesystem, decoding, and S3 pre-network error paths across MCP tools.

use super::{server_at, tool_json, write_file_at, Parameters, TempDir};
use rmcp::model::ErrorCode;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::fs;

fn params<T: DeserializeOwned>(value: Value) -> Parameters<T> {
    Parameters(serde_json::from_value(value).expect("params"))
}

fn blocker_fixture() -> (TempDir, crate::FfmServer, std::path::PathBuf) {
    let dir = TempDir::new().expect("temp");
    let (server, root) = server_at(&dir);
    write_file_at(&root.join("blocker"), "file");
    write_file_at(&root.join("src.txt"), "data");
    write_file_at(&root.join("nonempty/child.txt"), "keep");
    (dir, server, root)
}

#[test]
fn transfer_and_writing_tools_report_parent_blockers() {
    let (_dir, server, _) = blocker_fixture();
    for res in [
        server.copy(params(
            json!({"source": "src.txt", "destination": "blocker/out"}),
        )),
        server.move_rename(params(
            json!({"source": "src.txt", "destination": "blocker/out"}),
        )),
        server.delete(params(json!({"path": "nonempty", "recursive": false}))),
        server.write_file(params(json!({"path": "blocker/out", "content": "x"}))),
        server.create_directory(params(json!({"path": "blocker/sub"}))),
    ] {
        assert_eq!(res.unwrap_err().code, ErrorCode::INTERNAL_ERROR);
    }
}

#[test]
fn batch_copy_and_move_report_blocked_destination_directories() {
    let (_dir, server, _) = blocker_fixture();
    let cp_args = json!({"paths": ["src.txt"], "destination": "blocker/dest"});
    assert_eq!(
        tool_json(&server.batch_copy(params(cp_args)).unwrap())["total_errors"],
        1
    );
    let mv_args = json!({"paths": ["src.txt"], "destination": "blocker/dest"});
    assert_eq!(
        tool_json(&server.batch_move(params(mv_args)).unwrap())["total_errors"],
        1
    );

    let empty_dst = json!({"paths": [], "destination": "blocker/dest"});
    assert_eq!(
        server
            .batch_copy(params(empty_dst.clone()))
            .unwrap_err()
            .code,
        ErrorCode::INTERNAL_ERROR
    );
    assert_eq!(
        server.batch_move(params(empty_dst)).unwrap_err().code,
        ErrorCode::INTERNAL_ERROR
    );
}

#[test]
fn previews_report_invalid_sources_without_changing_valid_files() {
    let (_dir, server, root) = blocker_fixture();
    let copy = json!({
        "paths": ["absent/file", "nonempty", "src.txt"],
        "destination": "nonempty/subdir",
        "dry_run": true
    });
    let report = tool_json(&server.batch_copy(params(copy)).unwrap());
    assert_eq!(report["copied"], json!(["src.txt"]));
    assert_eq!(report["total_errors"], 2);
    assert_eq!(report["errors"][0]["path"], "absent/file");
    assert_eq!(report["errors"][1]["path"], "nonempty");
    assert!(!root.join("nonempty/subdir").exists());

    let delete = json!({"paths": ["missing", "src.txt"], "dry_run": true});
    let report = tool_json(&server.batch_delete(params(delete)).unwrap());
    assert_eq!(report["total_deleted"], 1);
    assert_eq!(report["total_errors"], 1);
    assert_eq!(report["errors"][0]["path"], "missing");
    assert_eq!(fs::read(root.join("src.txt")).unwrap(), b"data");
}

#[test]
fn invalid_utf8_files_reject_text_requests() {
    let dir = TempDir::new().expect("temp");
    let (server, root) = server_at(&dir);
    fs::write(root.join("raw.bin"), [0xff, b'\n']).expect("write bytes");
    let view = server
        .view_file(params(json!({"path": "raw.bin"})))
        .unwrap_err();
    let lines = server
        .read_lines(params(json!({"path": "raw.bin", "from": 1, "to": 2})))
        .unwrap_err();
    drop(server);
    assert_eq!(view.code, ErrorCode::INVALID_PARAMS);
    assert_eq!(lines.code, ErrorCode::INTERNAL_ERROR);
}
