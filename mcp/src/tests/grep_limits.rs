//! Purpose: One grep answer has a bounded size whatever the caller asks for.

use crate::tests::tool_json;
use crate::tools::search::GrepParams;
use crate::FfmServer;
use rmcp::handler::server::wrapper::Parameters;

fn grep(content: &str, max_results: usize) -> serde_json::Value {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("data.txt"), content).unwrap();
    let server = FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    let answer = server
        .grep(Parameters(GrepParams {
            path: root.path().display().to_string(),
            pattern: "needle".into(),
            extension: None,
            max_results,
        }))
        .unwrap();
    drop(server);
    tool_json(&answer)
}

#[test]
fn a_very_long_matching_line_is_cut() {
    let line = format!("needle {}", "é".repeat(200_000));
    let answer = grep(&line, 50);
    let content = answer["matches"][0]["content"].as_str().unwrap();
    assert!(content.chars().count() <= 2_000, "{} bytes", content.len());
    assert!(content.starts_with("needle "));
    assert_eq!(answer["matches"][0]["content_truncated"], true);
}

#[test]
fn an_enormous_result_limit_is_capped() {
    let answer = grep(&"needle\n".repeat(1_500), usize::MAX);
    assert_eq!(answer["count"], 1_000);
}
