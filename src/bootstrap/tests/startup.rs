//! Purpose: Start-up composition: a launch folder that is gone falls back to a
//! known one, and a replayed session gets none of what only live input gets.

use std::ffi::OsString;
use std::io;

use tempfile::TempDir;

use super::super::background::install_task_host;
use super::super::{early_cli, live_input, load_app_from};
use crate::history::Persistence;
use crate::models::token_usage::UsageAccess;
use crate::models::ProgramPause;

#[test]
fn startup_uses_a_known_directory_when_the_working_directory_disappears() {
    let root = TempDir::new().expect("root");
    let gone = Err(io::Error::from(io::ErrorKind::NotFound));
    let shell_directory = Some(root.path().to_path_buf());
    let app = load_app_from(gone, shell_directory, None, Persistence::SessionOnly)
        .expect("fallback directory");
    assert_eq!(app.left_panel.path, root.path());
    assert_eq!(app.right_panel.path, root.path());
}

#[test]
fn recording_rejects_linear_before_a_key_can_be_read_but_allows_the_browser() -> io::Result<()> {
    use crate::ops::{execute_command, system_open::take_opened};
    use crate::recording::Input;
    let root = TempDir::new()?;
    let path = root.path().join("session.jsonl");
    let args = [OsString::from("--record"), path.into_os_string()];
    let (input, disabled) = Input::from_args(&args, (80, 24))?;
    assert!(disabled.is_none());
    assert!(matches!(input, Input::Live(Some(_))));
    let mut app = super::app_in(root.path());
    app.live = live_input(&input);
    let error = execute_command(&mut app, "linear").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(error.to_string().contains("--record"));
    drop(take_opened());
    execute_command(&mut app, "gsc")?;
    assert!(take_opened().is_some());
    Ok(())
}

#[test]
fn a_replayed_session_has_no_live_process_or_network_permissions() {
    let root = TempDir::new().expect("root");
    let input = super::replay(root.path());
    let app = crate::test_support::netbox::app_in(root.path());
    assert!(matches!(
        super::super::font::attach(&app, &input),
        crate::font::Host::Detached
    ));
    let permissions = live_input(&input);
    assert_eq!(permissions.program_pause, ProgramPause::None);
    assert!(!permissions.elevation);
    assert!(matches!(permissions.usage, UsageAccess::Offline));
}

#[test]
fn startup_keeps_automatic_lsp_after_saving_but_replay_cannot_launch_it() -> io::Result<()> {
    use crate::{config::LspTrust, lsp::types::Access};
    let root = TempDir::new()?;
    let _homes = super::SandboxedHomes::new(root.path());
    let mut app = super::app_in(root.path());
    super::load_persisted(&mut app);
    assert_eq!(app.config.editor.lsp_trust, LspTrust::Automatic);
    app.config.editor.tab_size = 3;
    app.config.save()?;

    let mut restored = super::app_in(root.path());
    super::load_persisted(&mut restored);
    super::super::install_hosts(&mut restored, &super::replay(root.path()));
    assert_eq!(restored.config.editor.tab_size, 3);
    assert_eq!(restored.config.editor.lsp_trust, LspTrust::Automatic);
    let (_, server) = restored
        .config
        .lsp
        .for_path(&root.path().join("main.rs"))
        .expect("enabled Rust server");
    assert_eq!(server.command, "rust-analyzer");
    assert_eq!(restored.live.lsp_access, Access::Disabled);
    Ok(())
}

#[test]
fn early_cli_dispatches_things_patch_and_automation_and_skips_plain_args() {
    let things = early_cli(&[
        OsString::from("--things-patch"),
        OsString::from("--unknown"),
    ]);
    assert!(things.expect("things cli").is_err());

    let automation = early_cli(&[OsString::from("--automation"), OsString::from("--unknown")]);
    assert!(automation.expect("automation cli").is_err());

    assert!(early_cli(&[OsString::from("plain")]).is_none());
}

#[test]
fn missing_task_host_leaves_slot_empty() {
    let root = TempDir::new().expect("root");
    let panel = crate::models::Panel::new(root.path().to_path_buf()).expect("panel");
    let mut app = crate::models::App::with_panels(panel.clone(), panel);
    install_task_host(&mut app, None);
    assert!(app.task_host.host().is_none());
}
