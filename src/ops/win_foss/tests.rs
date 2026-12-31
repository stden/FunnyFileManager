//! Purpose: Unit tests for `win_foss` operations, install confirmations, report export, and commands.

use std::io;
use tempfile::TempDir;

mod guards;
mod parse_failures;

use super::*;
use crate::menu::MenuCommand;
use crate::models::win_foss::{classify, AppName, AppSource};
use crate::models::{Confirm, Panel};

fn app_record(name: &str) -> InstalledApp {
    InstalledApp {
        name: AppName::new(name).expect("name"),
        version: Some("1.0".to_owned()),
        publisher: Some("Publisher".to_owned()),
        source: AppSource::Registry,
        status: classify(name),
    }
}

#[test]
fn markdown_lists_unknown_apps_with_a_placeholder_for_missing_versions() {
    let mut app = app_record("Custom Widget");
    app.version = None;
    let markdown = format_markdown(&[app]);
    let (_, other) = markdown.split_once("## Other Installed Software").unwrap();
    assert!(other.contains("- Custom Widget (-, "));
    assert_eq!(markdown.matches("Custom Widget").count(), 1);
}

fn fixture() -> (TempDir, App) {
    let temp = TempDir::new().expect("temp");
    let panel = Panel::from_entries(temp.path().to_path_buf(), Vec::new());
    let app = App::with_panels(panel.clone(), panel);
    (temp, app)
}

#[test]
fn dialog_lifecycle_filters_details_rescan_and_closed_guards_work() {
    let (_temp, mut app) = fixture();
    move_cursor(&mut app, RowMotion::Next);
    cycle_filter(&mut app);
    open_detail(&mut app);
    request_install(&mut app);
    export_report(&mut app);

    open_with(
        &mut app,
        vec![app_record("Microsoft Edge"), app_record("SumatraPDF")],
    );
    assert!(matches!(current_mode(&app), Some(WinFossMode::List)));
    assert!(app.status_text().contains("2 apps scanned"));

    move_cursor(&mut app, RowMotion::Next);
    cycle_filter(&mut app);
    assert!(app.status_text().contains("Filter: OpenSource"));
    open_detail(&mut app);
    request_install(&mut app);
    assert!(app.status_text().contains("no automated winget"));
    back_to_list(&mut app);

    rescan_with(&mut app, || vec![app_record("Zoom Workplace")]);
    assert!(app.status_text().contains("1 apps scanned"));
    close(&mut app);
    assert!(current_mode(&app).is_none());
}

#[test]
fn install_confirm_toggles_and_cancels_cleanly() {
    let (_temp, mut app) = fixture();
    open_with(&mut app, vec![app_record("Microsoft Edge")]);

    request_install(&mut app);
    assert!(matches!(
        current_mode(&app),
        Some(WinFossMode::ConfirmInstall {
            answer: Confirm::No,
            ..
        })
    ));
    toggle_confirm(&mut app);
    assert!(matches!(
        current_mode(&app),
        Some(WinFossMode::ConfirmInstall {
            answer: Confirm::Yes,
            ..
        })
    ));
    answer_confirm(&mut app, Confirm::No);
    assert!(matches!(current_mode(&app), Some(WinFossMode::List)));
    assert_eq!(app.status_text(), "Installation cancelled");

    request_install(&mut app);
    confirm_install(&mut app);
    assert!(matches!(current_mode(&app), Some(WinFossMode::List)));
}

#[cfg(not(windows))]
#[test]
fn confirming_a_windows_install_reports_an_unsupported_operation() {
    let (_temp, mut app) = fixture();
    open_with(&mut app, vec![app_record("Microsoft Edge")]);
    request_install(&mut app);
    answer_confirm(&mut app, Confirm::Yes);
    assert_eq!(current_mode(&app), Some(WinFossMode::List));
    assert!(app.status_text().contains("winget requires Windows"));
}

#[test]
fn install_confirm_runs_winget_and_reports_errors() {
    let (_temp, mut app) = fixture();
    open_with(&mut app, vec![app_record("Microsoft Edge")]);

    request_install(&mut app);
    toggle_confirm(&mut app);
    install::confirm_with_tools(&mut app, &|_, _| Err(io::Error::other("winget failed")));
    assert!(app.status_text().contains("winget failed"));

    request_install(&mut app);
    toggle_confirm(&mut app);
    confirm_install_with(&mut app, |id| {
        assert_eq!(id.as_str(), "Mozilla.Firefox");
        Ok(())
    });
    assert!(matches!(current_mode(&app), Some(WinFossMode::List)));
    assert!(app.status_text().contains("Installed Mozilla Firefox"));
}

#[test]
fn export_report_writes_markdown_file_in_active_panel() {
    let (temp, mut app) = fixture();
    open_with(
        &mut app,
        vec![
            app_record("Microsoft Edge"),
            app_record("Far Manager 3"),
            app_record("Vulkan Runtime"),
        ],
    );
    export_report(&mut app);
    let report_path = temp.path().join("windows-opensource-alternatives.md");
    assert!(report_path.is_file());
    let markdown = std::fs::read_to_string(&report_path).expect("report");
    assert!(markdown.contains("Microsoft Edge"));
    assert!(markdown.contains("Mozilla.Firefox"));
    assert!(markdown.contains("Far Manager 3"));
    assert!(markdown.contains("Vulkan Runtime"));
    assert!(app.status_text().contains("Saved OpenSource report"));
}

#[test]
fn command_and_menu_dispatch_open_or_guard_by_platform() {
    let (_temp, mut app) = fixture();
    crate::ops::execute_command(&mut app, "winfoss").expect("winfoss command");
    #[cfg(not(windows))]
    assert!(app.status_text().contains("Windows"));
    #[cfg(windows)]
    assert!(matches!(app.overlay, Overlay::WinFoss(_)));

    app.close_overlay();
    crate::ops::execute_command(&mut app, "opensource").expect("opensource command");
    #[cfg(windows)]
    assert!(matches!(app.overlay, Overlay::WinFoss(_)));

    app.close_overlay();
    crate::ops::menu::execute(&mut app, MenuCommand::WindowsFoss);
    #[cfg(not(windows))]
    assert!(app.status_text().contains("Windows"));
    #[cfg(windows)]
    assert!(matches!(app.overlay, Overlay::WinFoss(_)));
}
