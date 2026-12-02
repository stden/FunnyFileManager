//! Purpose: Keyboard behavior tests for the Windows Optimizations overlay.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::models::win_opt::{
    OptimizationId, OptimizationStatus, WinOptAction, WinOptField, WinOptMode,
};
use crate::models::{App, Confirm, Overlay};
use crate::ops::win_opt::open_with;

fn test_app() -> App {
    let mut app = App::new().expect("app");
    open_with(&mut app, |_| OptimizationStatus::Default, false);
    app
}

fn press(app: &mut App, code: KeyCode) {
    assert!(crate::popup::process_popup_input(
        app,
        KeyEvent::new(code, KeyModifiers::NONE)
    ));
}

fn dialog(app: &App) -> &crate::models::WinOptDialog {
    let Overlay::WinOpt(dialog) = &app.overlay else {
        panic!("WinOpt should remain open");
    };
    dialog
}

#[test]
fn space_toggles_row_and_enter_advances_focus() {
    let mut app = test_app();
    assert!(!dialog(&app).rows[0].checked);

    press(&mut app, KeyCode::Char(' '));
    assert!(dialog(&app).rows[0].checked);
    assert_eq!(dialog(&app).field, WinOptField::Item(0));

    press(&mut app, KeyCode::Enter);
    assert!(!dialog(&app).rows[0].checked);
    assert_eq!(dialog(&app).field, WinOptField::Item(1));
}

#[test]
fn button_navigation_and_safe_preset_hotkey_work() {
    let mut app = test_app();
    if let Overlay::WinOpt(dialog) = &mut app.overlay {
        dialog.field = WinOptField::SafePreset;
        dialog.rows[6].checked = true;
    }

    press(&mut app, KeyCode::Right);
    assert_eq!(dialog(&app).field, WinOptField::Apply);
    press(&mut app, KeyCode::Left);
    assert_eq!(dialog(&app).field, WinOptField::SafePreset);

    press(&mut app, KeyCode::Char('s'));
    assert!(!dialog(&app).rows[6].checked);
    assert_eq!(dialog(&app).checked_ids().len(), 5);
}

#[test]
fn apply_opens_confirm_and_no_returns_to_checklist() {
    let mut app = test_app();
    if let Overlay::WinOpt(dialog) = &mut app.overlay {
        dialog.field = WinOptField::Apply;
    }

    press(&mut app, KeyCode::Enter);
    assert_eq!(
        dialog(&app).mode,
        WinOptMode::Confirm {
            action: WinOptAction::Apply,
            answer: Confirm::No,
        }
    );

    press(&mut app, KeyCode::Left);
    assert_eq!(
        dialog(&app).mode,
        WinOptMode::Confirm {
            action: WinOptAction::Apply,
            answer: Confirm::Yes,
        }
    );

    press(&mut app, KeyCode::Char('n'));
    assert_eq!(dialog(&app).mode, WinOptMode::Checklist);
}

#[test]
fn escape_and_cancel_button_close_overlay() {
    let mut app = test_app();
    press(&mut app, KeyCode::Esc);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.status_text(), "Windows optimizations closed");

    let mut app = test_app();
    if let Overlay::WinOpt(dialog) = &mut app.overlay {
        dialog.field = WinOptField::Cancel;
    }
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(OptimizationId::ALL.len(), 7);
}

#[test]
fn handler_declines_when_win_opt_is_closed() {
    let mut app = test_app();
    app.close_overlay();
    assert!(!super::process(
        &mut app,
        KeyCode::Enter,
        KeyModifiers::NONE
    ));
}
