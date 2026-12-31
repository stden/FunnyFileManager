//! Unit tests: each answer reaches its operation, and a failure reaches the
//! status bar.

use tempfile::TempDir;

use super::{confirm_question, submit_input};
use crate::models::{AiClient, InputPurpose, QuestionPurpose};
use crate::test_support::netbox::{app_in, name, session};

#[test]
fn the_copy_name_copies_the_session_and_a_taken_one_is_refused() {
    let dir = TempDir::new().expect("temp dir");
    let mut app = app_in(dir.path());
    app.sessions.upsert(session("a.test", None));
    submit_input(
        &mut app,
        InputPurpose::DuplicateSession(name("a.test")),
        "b",
    );
    assert!(app.sessions.find(&name("b")).is_some());
    submit_input(
        &mut app,
        InputPurpose::DuplicateSession(name("a.test")),
        "b",
    );
    assert_eq!(
        app.status_text(),
        "Error: NetBox: a session named b already exists"
    );
}

#[test]
fn an_import_path_is_imported_or_its_failure_reported() {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(
        dir.path().join("x.netbox"),
        "<NetBox><Sessions><Session><HostName>h.test</HostName></Session></Sessions></NetBox>",
    )
    .expect("write");
    let mut app = app_in(dir.path());
    submit_input(
        &mut app,
        InputPurpose::ImportNetBox,
        &dir.path().join("x.netbox").display().to_string(),
    );
    assert!(app.sessions.find(&name("h.test")).is_some());
    submit_input(&mut app, InputPurpose::ImportNetBox, "missing.netbox");
    assert!(
        app.status_text()
            .starts_with("Error: NetBox: cannot read the file: "),
        "{}",
        app.status_text()
    );
}

#[test]
fn yes_to_the_delete_question_deletes_and_a_missing_session_is_reported() {
    let dir = TempDir::new().expect("temp dir");
    let mut app = app_in(dir.path());
    app.sessions.upsert(session("a.test", None));
    confirm_question(&mut app, QuestionPurpose::DeleteSession(name("a.test")));
    assert_eq!(app.sessions.len(), 0);
    confirm_question(&mut app, QuestionPurpose::DeleteSession(name("a.test")));
    assert_eq!(app.status_text(), "Error: NetBox: no session named a.test");
}

#[test]
fn ftp_connect_prompt_saves_session_and_opens_login_or_reports_error() {
    let dir = TempDir::new().expect("temp dir");
    let mut app = app_in(dir.path());
    submit_input(
        &mut app,
        InputPurpose::FtpConnect(crate::models::PanelSide::Right),
        "ftps://example.test/pub",
    );
    assert!(matches!(app.overlay, crate::models::Overlay::Remote(_)));
    assert!(app.sessions.find(&name("example.test")).is_some());

    app.close_overlay();
    submit_input(
        &mut app,
        InputPurpose::FtpConnect(crate::models::PanelSide::Left),
        "http://example.test",
    );
    assert!(app.status_text().starts_with("Error: FTP:"));

    submit_input(
        &mut app,
        InputPurpose::TorrentFolder("missing.torrent".into()),
        "",
    );
    assert!(app.status_text().starts_with("Error: "));

    confirm_question(&mut app, QuestionPurpose::ResetClient(AiClient::Gemini));
    assert!(app.status_text().starts_with("Error: "));
    confirm_question(&mut app, QuestionPurpose::ArchiveChats(AiClient::Codex));
    assert!(app.status_text().starts_with("Error: "));
}
