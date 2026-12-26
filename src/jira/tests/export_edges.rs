//! Purpose: Edge-case unit tests for Jira ticket export and markdown rendering.

use serde_json::json;

use super::super::export::{
    export_snapshot_at, export_tickets, validate_issue_key, write_file, SnapshotStamp,
};
use super::super::markdown::render_issue_md;
use crate::values::jira::{JiraComment, JiraError, JiraIssue, JiraUser};

fn blank_author_issue() -> JiraIssue {
    JiraIssue {
        key: "DEMO-55".into(),
        summary: "Edge cases".into(),
        issue_type: "Task".into(),
        status: "Open".into(),
        priority: "Low".into(),
        updated: "2026-11-22".into(),
        assignee: String::new(),
        description: String::new(),
        comments: vec![JiraComment {
            id: "1".into(),
            author_name: String::new(),
            author_key: String::new(),
            updated: "2026-11-22T01:02:03".into(),
            body: "   ".into(),
        }],
        raw: json!({"key": "DEMO-55"}),
    }
}

#[test]
fn render_and_export_handle_missing_author_blank_comment_and_io_error() {
    let issue = blank_author_issue();
    let rendered = render_issue_md("https://jira.example.test", &issue);
    assert!(rendered.contains("#### ? 2026-11-22"));

    let temp = tempfile::TempDir::new().expect("temp");
    let report = export_tickets(
        temp.path(),
        "https://jira.example.test",
        None,
        &[issue],
        false,
    )
    .expect("export without user");
    assert_eq!(report.written, 2);

    let err = write_file(temp.path(), "cannot overwrite directory").unwrap_err();
    assert!(matches!(err, JiraError::Io(_)));
}

fn alice() -> JiraUser {
    JiraUser {
        name: "alice".into(),
        key: "alice".into(),
        display_name: "Alice".into(),
    }
}

#[test]
fn validate_issue_key_accepts_valid_and_rejects_bad() {
    assert!(validate_issue_key("A1_B-42").is_ok());
    for bad in ["a-1", "A$-1", "A-x", "NO_DASH", "-1", "A-"] {
        assert!(matches!(validate_issue_key(bad), Err(JiraError::Config(_))));
    }
}

#[test]
fn export_tickets_rejects_blockers_and_invalid_keys() {
    let temp = tempfile::TempDir::new().expect("temp");
    let blocker = temp.path().join("blocker");
    std::fs::write(&blocker, b"file").expect("file");
    let mut issue = blank_author_issue();
    let one = std::slice::from_ref(&issue);
    assert!(matches!(
        export_tickets(&blocker, "https://j.test", None, one, false),
        Err(JiraError::Io(_))
    ));
    std::fs::write(temp.path().join("DEMO-55"), b"file").expect("ticket blocker");
    assert!(matches!(
        export_tickets(temp.path(), "https://j.test", None, one, false),
        Err(JiraError::Io(_))
    ));
    issue.key = "bad-key".into();
    assert!(matches!(
        export_tickets(temp.path(), "https://j.test", None, &[issue], false),
        Err(JiraError::Config(_))
    ));
}

#[test]
fn export_tickets_surfaces_destination_file_write_errors() {
    let temp = tempfile::TempDir::new().expect("temp");
    let mut issue = blank_author_issue();
    issue.comments[0].author_name = "alice".into();
    for (dir, file) in [
        ("s1", "desc.md"),
        ("s2", "issue.md"),
        ("s3", "comment.md"),
        ("s4", "comment.id"),
    ] {
        let base = temp.path().join(dir);
        std::fs::create_dir_all(base.join("DEMO-55").join(file)).expect("dir");
        let err = export_tickets(
            &base,
            "https://j.test",
            Some(&alice()),
            std::slice::from_ref(&issue),
            true,
        );
        assert!(matches!(err, Err(JiraError::Io(_))), "{file}");
    }
}

#[test]
fn export_snapshot_at_surfaces_root_blocker() {
    let temp = tempfile::TempDir::new().expect("temp");
    let issue = blank_author_issue();
    let blocker = temp.path().join("snap_blocker");
    std::fs::write(&blocker, b"file").expect("file");
    let stamp = SnapshotStamp {
        date_stamp: "2026-11-22",
        time_stamp: "101500",
        exported_at: "2026-11-22T10:15:00+02:00",
    };
    let res = export_snapshot_at(
        &blocker,
        "https://j.test",
        &alice(),
        std::slice::from_ref(&issue),
        1,
        "jql",
        &stamp,
    );
    assert!(matches!(res, Err(JiraError::Io(_))));
}

#[test]
fn export_snapshot_at_surfaces_staging_dir_blocker() {
    let temp = tempfile::TempDir::new().expect("temp");
    let issue = blank_author_issue();
    let nested = temp.path().join("snap_nested");
    std::fs::create_dir_all(nested.join("jira_exports")).expect("mkdir");
    std::fs::write(nested.join("jira_exports/.bad"), b"file").expect("file");
    let bad_stamp = SnapshotStamp {
        date_stamp: "bad/2026-11-22",
        time_stamp: "101500",
        exported_at: "2026-11-22T10:15:00+02:00",
    };
    let res = export_snapshot_at(
        &nested,
        "https://j.test",
        &alice(),
        std::slice::from_ref(&issue),
        1,
        "jql",
        &bad_stamp,
    );
    assert!(matches!(res, Err(JiraError::Io(_))));
}
