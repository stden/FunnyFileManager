//! Purpose: A deleting or rewriting pattern can be told to respect case.

use crate::tools::patterns::{DeleteByPatternParams, ReplaceParams};
use crate::FfmServer;
use rmcp::handler::server::wrapper::Parameters;
use serde_json::json;

fn server(root: &tempfile::TempDir) -> FfmServer {
    FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    )
}

#[test]
fn a_case_sensitive_deletion_keeps_the_other_case() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("keep.tmp"), "x").unwrap();
    std::fs::write(root.path().join("drop.TMP"), "x").unwrap();
    let params: DeleteByPatternParams = serde_json::from_value(json!({
        "path": root.path(), "pattern": "*.TMP", "case_sensitive": true
    }))
    .unwrap();
    server(&root).delete_by_pattern(Parameters(params)).unwrap();
    assert!(
        root.path().join("keep.tmp").exists(),
        "keep.tmp was deleted"
    );
    assert!(!root.path().join("drop.TMP").exists());
}

#[test]
fn a_case_sensitive_name_filter_limits_replacement() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("keep.tmp"), "old").unwrap();
    let params: ReplaceParams = serde_json::from_value(json!({
        "path": root.path(), "find": "old", "replace": "new",
        "name_pattern": "*.TMP", "case_sensitive": true
    }))
    .unwrap();
    server(&root).replace(Parameters(params)).unwrap();
    let content = std::fs::read_to_string(root.path().join("keep.tmp")).unwrap();
    assert_eq!(content, "old");
}

#[test]
fn a_case_sensitive_deletion_tells_letters_outside_ascii_apart() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("keep-ä.tmp"), "x").unwrap();
    std::fs::write(root.path().join("drop-Ä.tmp"), "x").unwrap();
    let params: DeleteByPatternParams = serde_json::from_value(json!({
        "path": root.path(), "pattern": "*-Ä.tmp", "case_sensitive": true
    }))
    .unwrap();
    server(&root).delete_by_pattern(Parameters(params)).unwrap();
    assert!(root.path().join("keep-ä.tmp").exists());
    assert!(!root.path().join("drop-Ä.tmp").exists());
}
