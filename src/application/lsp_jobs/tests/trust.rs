//! Purpose: Verify automatic workspace approval starts servers without a modal and rejects stale events.

use super::super::*;
use crate::test_support::project::project_root;
use crate::{
    lsp::manager::{Envelope, Event},
    models::{lsp::Dialog, Editor, Overlay},
};

#[test]
fn automatic_trust_approves_only_the_current_editor_without_a_popup() {
    let root = project_root();
    let mut app = tests_session::fixture(&root);
    let owner = app.get_editor().unwrap().lsp.id;
    assert!(apply_event(
        &mut app,
        Envelope(owner, Event::TrustRequired(root.path().to_path_buf()))
    ));
    let editor = app.get_editor().unwrap();
    assert!(editor.lsp.popup.is_none());
    assert_eq!(editor.lsp.state, ServerState::Starting);
    assert!(editor.lsp.intent == Intent::Trust);
    app.get_editor_mut().unwrap().lsp.intent = Intent::None;
    assert!(!apply_event(
        &mut app,
        Envelope(
            crate::lsp::types::DocumentId::default(),
            Event::TrustRequired(root.path().to_path_buf())
        )
    ));
    assert!(app.get_editor().unwrap().lsp.intent == Intent::None);
}

fn ready_without_a_trust_prompt(controller: &mut EditorLspController, app: &mut App) {
    tests_session::pump_until(controller, app, |editor| {
        editor.lsp.state == ServerState::Ready
            || matches!(editor.lsp.popup, Some(Dialog::Trust { .. }))
    });
    assert_eq!(app.get_editor().unwrap().lsp.state, ServerState::Ready);
    assert!(app.get_editor().unwrap().lsp.popup.is_none());
}

#[test]
fn default_trust_starts_restarts_and_opens_another_workspace_without_confirmation() {
    let root = project_root();
    let mut app = tests_session::fixture(&root);
    let mut controller = EditorLspController::default();
    ready_without_a_trust_prompt(&mut controller, &mut app);
    tests_session::pump_until(&mut controller, &mut app, |editor| {
        !editor.lsp.diagnostics.is_empty()
    });
    assert!(!controller.pump(&mut app));
    app.get_editor_mut().unwrap().lsp.intent = Intent::Restart;
    controller.pump(&mut app);
    ready_without_a_trust_prompt(&mut controller, &mut app);
    let other = project_root();
    app.set_overlay(Overlay::Editor(Editor::from_content(
        "other.rs".into(),
        other.path().join("other.rs"),
        "fn other() {}",
    )));
    ready_without_a_trust_prompt(&mut controller, &mut app);
    app.close_overlay();
    controller.pump(&mut app);
}

#[test]
fn explicit_prompt_policy_still_requires_confirmation() {
    let root = project_root();
    let mut app = tests_session::fixture(&root);
    app.config.editor.lsp_trust = crate::config::LspTrust::Prompt;
    let owner = app.get_editor().unwrap().lsp.id;
    apply_event(
        &mut app,
        Envelope(owner, Event::TrustRequired(root.path().to_path_buf())),
    );
    let editor = app.get_editor().unwrap();
    assert!(matches!(
        editor.lsp.popup,
        Some(Dialog::Trust { allow: false, .. })
    ));
    assert_eq!(editor.lsp.state, ServerState::Untrusted);
    assert!(editor.lsp.intent == Intent::None);
}

#[test]
fn disabled_server_never_starts_a_worker_under_default_trust() {
    let root = project_root();
    let mut app = tests_session::fixture(&root);
    app.config.lsp.0.get_mut("rust").unwrap().enabled = crate::config::Enablement::Disabled;
    let mut controller = EditorLspController::default();
    assert!(!controller.pump(&mut app));
    assert!(controller.manager.is_none());
    assert!(app.get_editor().unwrap().lsp.popup.is_none());
}

#[test]
fn replay_and_headless_sessions_cannot_launch_or_install_servers() {
    let root = project_root();
    let mut app = tests_session::fixture(&root);
    app.live = crate::models::LiveInput::default();
    let mut controller = EditorLspController::default();
    assert!(!controller.pump(&mut app));
    assert!(controller.manager.is_none());
    app.live.lsp_access = crate::lsp::types::Access::Live;
    app.live.terminal_mode = crate::models::TerminalMode::Headless;
    app.get_editor_mut().unwrap().lsp.intent = Intent::Restart;
    assert!(controller.pump(&mut app));
    assert!(controller.manager.is_none());
    assert_eq!(
        app.get_editor().unwrap().notice.as_deref(),
        Some("LSP is disabled for this file")
    );
}

#[test]
fn replay_discards_an_unsent_approval_and_closes_the_waiting_session() {
    let root = project_root();
    let mut app = super::app(&root);
    let owner = app.get_editor().unwrap().lsp.id;
    let (manager, receiver) = crate::lsp::manager::tests_fixture::detached(1);
    let mut controller = EditorLspController {
        manager: Some(manager),
        ..Default::default()
    };
    controller.pump(&mut app);
    assert!(matches!(receiver.try_recv(), Ok(Command::Open(..))));
    let trust = Event::TrustRequired(root.path().to_path_buf());
    assert!(apply_event(&mut app, Envelope(owner, trust)));
    assert!(app.get_editor().unwrap().lsp.intent == Intent::Trust);

    // A previous live tick may have already queued a trust reply when the
    // worker's channel was full. It must not be sent on the next replay tick.
    controller.pending.push_back(Command::Trust(owner));
    app.live = crate::models::LiveInput::default();
    assert!(controller.pump(&mut app));
    assert!(matches!(receiver.try_recv(), Ok(Command::Close)));
    assert!(receiver.try_recv().is_err());
    assert!(app.get_editor().unwrap().lsp.intent == Intent::None);
}

#[test]
fn automatic_trust_reports_a_missing_server_without_an_install_recipe() {
    let root = project_root();
    let mut app = super::app(&root);
    let server = app.config.lsp.0.get_mut("rust").unwrap();
    server.command = root
        .path()
        .join("missing.exe")
        .to_string_lossy()
        .into_owned();
    server.install = None;
    let mut controller = EditorLspController::default();
    tests_session::pump_until(&mut controller, &mut app, |editor| {
        editor.lsp.state == ServerState::Unavailable || editor.lsp.popup.is_some()
    });
    let editor = app.get_editor_mut().unwrap();
    assert_eq!(editor.lsp.state, ServerState::Unavailable);
    assert!(editor.lsp.popup.is_none());
    editor.insert_char('x');
    assert!(editor.lines[0].contains('x'));
}

#[test]
fn default_policy_forwards_the_install_recipe_and_approval_for_each_catalog_server() {
    let root = project_root();
    let mut app = tests_session::fixture(&root);
    app.config.lsp = crate::config::LspSettings::default();
    for (language, server) in &crate::config::LspSettings::catalog().0 {
        let name = format!("source.{}", server.extensions.first().unwrap());
        let editor = Editor::from_content(name.clone(), root.path().join(name), "");
        let owner = editor.lsp.id;
        app.set_overlay(Overlay::Editor(editor));
        let (manager, receiver) = crate::lsp::manager::tests_fixture::detached(1);
        let mut controller = EditorLspController {
            manager: Some(manager),
            ..Default::default()
        };
        controller.pump(&mut app);
        assert!(matches!(receiver.try_recv(), Ok(Command::Open(id, cfg, _))
            if &id == language && cfg.install == server.install));
        let trust = Event::TrustRequired(root.path().to_path_buf());
        assert!(apply_event(&mut app, Envelope(owner, trust)));
        controller.pump(&mut app);
        assert!(matches!(receiver.try_recv(), Ok(Command::Trust(id)) if id == owner));
    }
}
