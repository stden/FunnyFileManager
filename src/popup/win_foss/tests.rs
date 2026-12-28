//! Purpose: Keyboard routing tests for the Windows open-source alternatives overlay.

mod shortcuts;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tempfile::TempDir;

use crate::models::win_foss::{
    classify, AppName, AppSource, FossFilter, InstalledApp, WinFossMode,
};
use crate::models::{App, Confirm, Overlay, Panel};
use crate::ops::win_foss::{current_mode, open_with};
use crate::popup::process_popup_input;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn paging_clamps_to_inventory_and_f2_exports_the_report() {
    let (temp, mut app) = sample_app();
    process_popup_input(&mut app, key(KeyCode::PageDown));
    assert_eq!(selected_name(&app), Some("WinRAR"));
    process_popup_input(&mut app, key(KeyCode::PageUp));
    assert_eq!(selected_name(&app), Some("Microsoft Edge"));
    process_popup_input(&mut app, key(KeyCode::F(2)));
    let report = temp.path().join("windows-opensource-alternatives.md");
    let text = std::fs::read_to_string(report).unwrap();
    assert!(text.contains("Microsoft Edge"));
    assert!(text.contains("WinRAR"));
    process_popup_input(&mut app, key(KeyCode::Char('C')));
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn modified_shortcuts_leave_the_install_prompt_at_no() {
    let (_temp, mut app) = sample_app();
    let ctrl = |ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL);
    process_popup_input(&mut app, ctrl('i'));
    assert_eq!(current_mode(&app), Some(WinFossMode::List));
    process_popup_input(&mut app, key(KeyCode::Enter));
    process_popup_input(&mut app, ctrl('b'));
    assert_eq!(current_mode(&app), Some(WinFossMode::Detail));
    process_popup_input(&mut app, key(KeyCode::Char('b')));
    assert_eq!(current_mode(&app), Some(WinFossMode::List));
    process_popup_input(&mut app, key(KeyCode::Char('i')));
    process_popup_input(&mut app, ctrl('y'));
    assert!(matches!(
        current_mode(&app),
        Some(WinFossMode::ConfirmInstall {
            answer: Confirm::No,
            ..
        })
    ));
    process_popup_input(&mut app, key(KeyCode::Esc));
    assert_eq!(current_mode(&app), Some(WinFossMode::List));
}

#[test]
fn enter_from_detail_defaults_to_declining_installation() {
    let (_temp, mut app) = sample_app();
    process_popup_input(&mut app, key(KeyCode::Enter));
    process_popup_input(&mut app, key(KeyCode::Enter));
    assert!(matches!(
        current_mode(&app),
        Some(WinFossMode::ConfirmInstall {
            answer: Confirm::No,
            ..
        })
    ));
    process_popup_input(&mut app, key(KeyCode::Enter));
    assert_eq!(current_mode(&app), Some(WinFossMode::List));
}

fn sample_app() -> (TempDir, App) {
    let temp = TempDir::new().expect("temp");
    let panel = Panel::from_entries(temp.path().to_path_buf(), Vec::new());
    let mut app = App::with_panels(panel.clone(), panel);
    open_with(
        &mut app,
        vec![
            InstalledApp {
                name: AppName::new("Microsoft Edge").expect("name"),
                version: None,
                publisher: None,
                source: AppSource::Registry,
                status: classify("Microsoft Edge"),
            },
            InstalledApp {
                name: AppName::new("WinRAR").expect("name"),
                version: None,
                publisher: None,
                source: AppSource::Registry,
                status: classify("WinRAR"),
            },
        ],
    );
    (temp, app)
}

fn selected_name(app: &App) -> Option<&str> {
    let Overlay::WinFoss(dialog) = &app.overlay else {
        return None;
    };
    dialog.selected_app().map(|a| a.name.as_str())
}

#[test]
fn navigation_and_filter_keys_move_selection_and_cycle_modes() {
    let (_temp, mut app) = sample_app();
    assert!(!super::process(
        &mut App::new().expect("app"),
        KeyCode::Esc,
        KeyModifiers::NONE
    ));
    assert_eq!(selected_name(&app), Some("Microsoft Edge"));
    process_popup_input(&mut app, key(KeyCode::Down));
    assert_eq!(selected_name(&app), Some("WinRAR"));
    process_popup_input(&mut app, key(KeyCode::Up));
    assert_eq!(selected_name(&app), Some("Microsoft Edge"));
    process_popup_input(&mut app, key(KeyCode::End));
    assert_eq!(selected_name(&app), Some("WinRAR"));
    process_popup_input(&mut app, key(KeyCode::Home));
    assert_eq!(selected_name(&app), Some("Microsoft Edge"));

    process_popup_input(&mut app, key(KeyCode::Tab));
    let Overlay::WinFoss(dialog) = &app.overlay else {
        panic!("open");
    };
    assert_eq!(dialog.filter, FossFilter::OpenSource);
    process_popup_input(&mut app, key(KeyCode::Char('f')));
    let Overlay::WinFoss(dialog) = &app.overlay else {
        panic!("open");
    };
    assert_eq!(dialog.filter, FossFilter::All);
}

#[test]
fn detail_and_confirm_keys_open_toggle_and_cancel() {
    let (_temp, mut app) = sample_app();
    process_popup_input(&mut app, key(KeyCode::Enter));
    assert!(matches!(current_mode(&app), Some(WinFossMode::Detail)));

    process_popup_input(&mut app, key(KeyCode::Char('i')));
    assert!(matches!(
        current_mode(&app),
        Some(WinFossMode::ConfirmInstall {
            answer: Confirm::No,
            ..
        })
    ));
    process_popup_input(&mut app, key(KeyCode::Right));
    assert!(matches!(
        current_mode(&app),
        Some(WinFossMode::ConfirmInstall {
            answer: Confirm::Yes,
            ..
        })
    ));
    process_popup_input(&mut app, key(KeyCode::Char('n')));
    assert!(matches!(current_mode(&app), Some(WinFossMode::List)));
}

#[test]
fn export_back_and_close_keys_trigger_actions() {
    let (temp, mut app) = sample_app();
    process_popup_input(&mut app, key(KeyCode::Char('e')));
    assert!(temp
        .path()
        .join("windows-opensource-alternatives.md")
        .is_file());

    process_popup_input(&mut app, key(KeyCode::Enter));
    process_popup_input(&mut app, key(KeyCode::Backspace));
    assert!(matches!(current_mode(&app), Some(WinFossMode::List)));

    process_popup_input(&mut app, key(KeyCode::Esc));
    assert!(matches!(app.overlay, Overlay::None));
}
