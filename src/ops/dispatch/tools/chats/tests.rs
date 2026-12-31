//! All fixtures are isolated and no real logout command is executed.
use super::*;
use std::fs;

#[test]
fn test_session_summary_orders_by_recency_without_exposing_parent_paths() {
    let chat = |name: &str, seconds| Chat {
        path: Path::new("private-project").join(name),
        size: 12,
        modified: SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(seconds),
    };
    let mut lines = Vec::new();
    describe(
        &mut lines,
        AiClient::Claude,
        vec![chat("old.jsonl", 1), chat("new.jsonl", 2)],
    );
    let mut rows = lines.iter();
    assert!(rows.next().unwrap().contains("Claude Code | 2 sessions"));
    assert!(rows.next().unwrap().ends_with("new.jsonl"));
    assert!(rows.next().unwrap().ends_with("old.jsonl"));
    assert!(!lines.join("\n").contains("private-project"));
}

#[test]
fn test_archive_keeps_existing_backup_and_can_be_repeated() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join(".codex/archived_sessions");
    fs::create_dir_all(&dir).unwrap();
    let old = SystemTime::now() - std::time::Duration::from_hours(25);
    for name in ["rollout-a.jsonl", "rollout-b.jsonl"] {
        let file = fs::File::create(dir.join(name)).unwrap();
        file.set_modified(old).unwrap();
    }
    let backup = dir.join("rollout-b.jsonl.ffm-archived");
    fs::write(&backup, "existing").unwrap();
    let run = || archive(temp.path(), AiClient::Codex).unwrap();
    assert!(run().starts_with("Archived 1 "));
    assert!(run().starts_with("Archived 0 "));
    assert!(dir.join("rollout-a.jsonl.ffm-archived").exists());
    assert!(!dir.join("rollout-a.jsonl").exists());
    assert!(dir.join("rollout-b.jsonl").exists());
    assert_eq!(fs::read_to_string(backup).unwrap(), "existing");
}

#[test]
fn test_scan_fails_closed_when_budget_is_exhausted() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("rollout-a.jsonl"), "text").unwrap();
    let mut chats = Vec::new();
    let mut budget = 0;
    let error = scan(AiClient::Codex, temp.path(), 0, &mut budget, &mut chats).unwrap_err();
    assert!(error.to_string().contains("Too many"));
    assert!(chats.is_empty());
}

#[test]
fn test_chat_controls_default_to_no_for_all_six_actions() {
    use crate::models::{Confirm, Panel, QuestionPurpose};
    use crossterm::event::KeyCode;
    let temp = tempfile::tempdir().unwrap();
    let panel = Panel::new(temp.path().to_owned()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    assert!(open(&mut app).is_err());
    app.live.mcp_host.home = Some(temp.path().to_owned());
    for (number, function, client) in [
        ('1', 5, AiClient::Codex),
        ('2', 6, AiClient::Gemini),
        ('3', 7, AiClient::Claude),
    ] {
        for (key, purpose) in [
            (KeyCode::Char(number), QuestionPurpose::ResetClient(client)),
            (KeyCode::F(function), QuestionPurpose::ArchiveChats(client)),
        ] {
            open(&mut app).unwrap();
            crate::popup::process_popup_input(&mut app, key.into());
            let Overlay::Question(question) = &app.overlay else {
                panic!("missing confirmation")
            };
            assert_eq!(question.purpose(), &purpose);
            assert_eq!(question.answer(), Confirm::No);
            crate::popup::process_popup_input(&mut app, KeyCode::Esc.into());
            assert!(!matches!(app.overlay, Overlay::Question(_)));
        }
    }
}
#[test]
fn filters_transcripts_and_leaves_recent_chats_alone() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join(".codex/sessions/2026/01/01");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rollout-demo.jsonl");
    fs::write(&path, "test").unwrap();
    fs::write(dir.join("other.jsonl"), "ignore").unwrap();
    assert_eq!(list(temp.path(), AiClient::Codex).unwrap().len(), 1);
    archive(temp.path(), AiClient::Codex).unwrap();
    assert!(path.exists());
    assert!(transcript(
        AiClient::Gemini,
        Path::new("tmp/demo/chats/session-1.json"),
        2
    ));
    assert!(transcript(
        AiClient::Claude,
        Path::new("projects/demo/1.jsonl"),
        1
    ));
    assert!(!transcript(
        AiClient::Claude,
        Path::new("projects/demo/other/a.jsonl"),
        2
    ));
}

#[test]
fn open_reports_unreadable_profile_and_describe_handles_out_of_range_times() {
    let temp = tempfile::tempdir().unwrap();
    let panel = crate::models::Panel::new(temp.path().to_owned()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    fs::write(temp.path().join(".codex"), "not a directory").unwrap();
    app.live.mcp_host.home = Some(temp.path().to_owned());
    open(&mut app).unwrap();
    let viewer = app.get_viewer().unwrap();
    assert!(viewer.lines.iter().any(|l| l.starts_with("Codex: ")));

    let mut lines = Vec::new();
    describe(
        &mut lines,
        AiClient::Gemini,
        vec![Chat {
            path: temp.path().join("s.json"),
            size: 3,
            modified: SystemTime::UNIX_EPOCH + std::time::Duration::new(300_000_000_000, 1),
        }],
    );
    assert!(lines.iter().any(|l| l.contains("  ?  ")));
}

#[test]
fn confirm_reports_missing_home_and_runs_erase_or_archive() {
    let temp = tempfile::tempdir().unwrap();
    let panel = crate::models::Panel::new(temp.path().to_owned()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    confirm(&mut app, AiClient::Gemini, true);
    assert!(app.status_text().starts_with("Error: "));

    fs::create_dir_all(temp.path().join(".gemini/tmp")).unwrap();
    app.live.mcp_host.home = Some(temp.path().to_owned());
    confirm(&mut app, AiClient::Gemini, false);
    assert!(app.status_text().contains("Archived 0"));
    confirm(&mut app, AiClient::Gemini, true);
    assert!(app.status_text().contains("Gemini CLI cache"));
}
