//! Purpose: A walk that stopped early or could not read something says so.

use crate::tests::tool_json;
use crate::FfmServer;
use rmcp::handler::server::wrapper::Parameters;
#[cfg(unix)]
use rmcp::{model::CallToolResult, ErrorData as McpError};
use serde_json::{json, Value};
#[cfg(unix)]
use std::path::Path;

fn server(root: &tempfile::TempDir) -> FfmServer {
    FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    )
}

fn args<T: serde::de::DeserializeOwned>(value: Value) -> Parameters<T> {
    Parameters(serde_json::from_value(value).unwrap())
}

#[cfg(unix)]
type Answer = Result<CallToolResult, McpError>;

#[cfg(unix)]
fn changing_tools(server: &FfmServer, path: &Path) -> Vec<(&'static str, Answer)> {
    let replace = json!({"path": path, "find": "a", "replace": "b", "dry_run": true});
    let delete = json!({"path": path, "pattern": "*.tmp", "dry_run": true});
    vec![
        ("replace", server.replace(args(replace))),
        ("delete_by_pattern", server.delete_by_pattern(args(delete))),
    ]
}

#[cfg(unix)]
fn reading_tools(server: &FfmServer, path: &Path) -> Vec<(&'static str, Answer)> {
    let whole = || json!({"path": path});
    let compare = json!({"left": path, "right": path.join("other")});
    vec![
        (
            "grep",
            server.grep(args(json!({"path": path, "pattern": "x"}))),
        ),
        ("disk_usage", server.disk_usage(args(whole()))),
        (
            "compare_directories",
            server.compare_directories(args(compare)),
        ),
        ("analyse_directory", server.analyse_directory(args(whole()))),
        ("find_duplicates", server.find_duplicates(args(whole()))),
        ("recent_files", server.recent_files(args(whole()))),
        ("largest_files", server.largest_files(args(whole()))),
        ("tree", server.tree(args(whole()))),
    ]
}

#[cfg(unix)]
#[test]
fn unreadable_folders_are_counted_not_silently_skipped() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let locked = root.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::create_dir(root.path().join("other")).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&locked).is_ok() {
        return; // root reads anything
    }
    let server = server(&root);
    let mut answers = changing_tools(&server, root.path());
    answers.extend(reading_tools(&server, root.path()));
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    drop(server);
    for (tool, answer) in answers {
        let answer = tool_json(&answer.unwrap());
        assert_eq!(answer["skipped_errors"], 1, "{tool}: {answer}");
        assert_eq!(answer["truncated"], false, "{tool}: {answer}");
    }
}

#[test]
fn a_grep_cut_at_the_result_limit_says_it_is_incomplete() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("a.txt"), "x\nx\n").unwrap();
    let server = server(&root);
    let cut = server
        .grep(args(
            json!({"path": root.path(), "pattern": "x", "max_results": 1}),
        ))
        .unwrap();
    let whole = server
        .grep(args(
            json!({"path": root.path(), "pattern": "x", "max_results": 2}),
        ))
        .unwrap();
    drop(server);
    assert_eq!(tool_json(&cut)["truncated"], true);
    assert_eq!(tool_json(&whole)["truncated"], false);
}
