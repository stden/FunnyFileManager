//! Confinement tests: every MCP tool rejects paths escaping the server root.

use super::{server_at, write_file_at, Parameters, TempDir};
use rmcp::model::ErrorCode;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

fn params<T: DeserializeOwned>(value: Value) -> Parameters<T> {
    Parameters(serde_json::from_value(value).expect("params"))
}

fn assert_confined(result: Result<rmcp::model::CallToolResult, rmcp::ErrorData>, name: &str) {
    let error = result.err().unwrap_or_else(|| panic!("{name} must fail"));
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS, "{name}: {error}");
}

fn external_fixture() -> (TempDir, TempDir, crate::FfmServer, String, String, String) {
    let (dir, outside) = (TempDir::new().expect("tmp"), TempDir::new().expect("out"));
    let (server, root) = server_at(&dir);
    write_file_at(&root.join("ok.txt"), "data");
    write_file_at(&outside.path().join("ext.txt"), "secret");
    let ext = outside.path().join("ext.txt").display().to_string();
    let dst = outside.path().join("new.txt").display().to_string();
    let out_dir = outside.path().display().to_string();
    (dir, outside, server, ext, dst, out_dir)
}

#[test]
fn transfer_tools_reject_escaping_paths() {
    let (_d, _o, srv, ext, dst, _) = external_fixture();
    for (name, res) in [
        (
            "copy src",
            srv.copy(params(json!({"source": &ext, "destination": "d"}))),
        ),
        (
            "copy dst",
            srv.copy(params(json!({"source": "ok.txt", "destination": &dst}))),
        ),
        (
            "mv src",
            srv.move_rename(params(json!({"source": &ext, "destination": "d"}))),
        ),
        (
            "mv dst",
            srv.move_rename(params(json!({"source": "ok.txt", "destination": &dst}))),
        ),
        ("delete", srv.delete(params(json!({"path": &ext})))),
    ] {
        assert_confined(res, name);
    }
}

#[test]
fn writing_tools_reject_escaping_paths() {
    let (_d, _o, srv, ext, dst, _) = external_fixture();
    for (name, res) in [
        (
            "write",
            srv.write_file(params(json!({"path": &dst, "content": "x"}))),
        ),
        (
            "append",
            srv.append_file(params(json!({"path": &ext, "content": "x"}))),
        ),
        ("mkdir", srv.create_directory(params(json!({"path": &dst})))),
    ] {
        assert_confined(res, name);
    }
}

#[test]
fn symlink_and_read_tools_reject_escaping_paths() {
    let (_d, _o, srv, ext, dst, _) = external_fixture();
    let cases = [
        (
            "sym target",
            srv.create_symlink(params(json!({"target": &ext, "link": "l"}))),
        ),
        (
            "sym link",
            srv.create_symlink(params(json!({"target": "ok.txt", "link": &dst}))),
        ),
        (
            "read_symlink",
            srv.read_symlink(params(json!({"path": &ext}))),
        ),
        ("view_file", srv.view_file(params(json!({"path": &ext})))),
        ("head_file", srv.head_file(params(json!({"path": &ext})))),
        ("read_lines", srv.read_lines(params(json!({"path": &ext})))),
        (
            "text_format",
            srv.text_format(params(json!({"path": &ext}))),
        ),
        ("tail_file", srv.tail_file(params(json!({"path": &ext})))),
    ];
    for (name, res) in cases {
        assert_confined(res, name);
    }
}

#[test]
fn compare_and_utility_tools_reject_escaping_paths() {
    let (_d, _o, srv, ext, _, out) = external_fixture();
    let cases = [
        ("file_stats", srv.file_stats(params(json!({"path": &ext})))),
        ("checksum", srv.file_checksum(params(json!({"path": &ext})))),
        ("disk_usage", srv.disk_usage(params(json!({"path": &ext})))),
        (
            "uniq",
            srv.unique_name(params(json!({"directory": &out, "filename": "a"}))),
        ),
        (
            "cd l",
            srv.compare_directories(params(json!({"left": &out, "right": "."}))),
        ),
        (
            "cd r",
            srv.compare_directories(params(json!({"left": ".", "right": &out}))),
        ),
        (
            "cf l",
            srv.compare_files(params(json!({"left": &ext, "right": "ok.txt"}))),
        ),
        (
            "cf r",
            srv.compare_files(params(json!({"left": "ok.txt", "right": &ext}))),
        ),
    ];
    for (name, res) in cases {
        assert_confined(res, name);
    }
}

#[test]
fn listing_and_search_tools_reject_escaping_paths() {
    let (_d, _o, srv, _, _, out) = external_fixture();
    let cases = [
        ("list", srv.list_directory(params(json!({"path": &out})))),
        ("sort", srv.sort_directory(params(json!({"path": &out})))),
        ("info", srv.get_file_info(params(json!({"path": &out})))),
        (
            "permissions",
            srv.permissions(params(json!({"path": &out}))),
        ),
        ("tree", srv.tree(params(json!({"path": &out})))),
        (
            "search",
            srv.search(params(json!({"path": &out, "pattern": "a"}))),
        ),
        (
            "grep",
            srv.grep(params(json!({"path": &out, "pattern": "a"}))),
        ),
        (
            "glob",
            srv.glob(params(json!({"path": &out, "pattern": "*"}))),
        ),
        ("find", srv.find(params(json!({"path": &out})))),
    ];
    for (name, res) in cases {
        assert_confined(res, name);
    }
}

#[test]
fn pattern_and_analysis_tools_reject_escaping_paths() {
    let (_d, _o, srv, _, _, out) = external_fixture();
    let rep = json!({"path": &out, "find": "a", "replace": "b", "dry_run": true});
    let del = json!({"path": &out, "pattern": "*", "dry_run": true});
    let cases = [
        ("replace", srv.replace(params(rep))),
        ("delete_pat", srv.delete_by_pattern(params(del))),
        (
            "analyse",
            srv.analyse_directory(params(json!({"path": &out}))),
        ),
        ("dupes", srv.find_duplicates(params(json!({"path": &out})))),
        ("recent", srv.recent_files(params(json!({"path": &out})))),
        ("largest", srv.largest_files(params(json!({"path": &out})))),
    ];
    for (name, res) in cases {
        assert_confined(res, name);
    }
}
