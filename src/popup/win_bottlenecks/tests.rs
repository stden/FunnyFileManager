//! Purpose: Keyboard tests for the Windows Performance Bottlenecks overlay.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::models::win_bottlenecks::{
    BottleneckField, BottleneckFinding, BottleneckId, BottleneckMode, BottleneckSeverity, Elevation,
};
use crate::models::{App, Confirm, Overlay};
use crate::ops::win_bottlenecks::open_with;

mod busy;

fn test_app() -> App {
    let mut app = App::new().expect("app");
    open_with(
        &mut app,
        vec![
            BottleneckFinding {
                id: BottleneckId::PowerThrottling,
                severity: BottleneckSeverity::Warning,
                detail: "Balanced".to_owned(),
                checked: false,
            },
            BottleneckFinding {
                id: BottleneckId::NtfsLastAccess,
                severity: BottleneckSeverity::Critical,
                detail: "Enabled".to_owned(),
                checked: false,
            },
        ],
        Elevation::Standard,
    );
    app
}

fn press(app: &mut App, code: KeyCode) {
    assert!(crate::popup::process_popup_input(
        app,
        KeyEvent::new(code, KeyModifiers::NONE)
    ));
}

fn dialog(app: &App) -> &crate::models::WinBottlenecksDialog {
    let Overlay::WinBottlenecks(dialog) = &app.overlay else {
        panic!("WinBottlenecks should remain open");
    };
    dialog
}

#[test]
fn space_enter_and_select_issues_hotkey_work() {
    let mut app = test_app();
    assert!(dialog(&app).findings[0].checked);
    press(&mut app, KeyCode::Char(' '));
    assert!(!dialog(&app).findings[0].checked);

    press(&mut app, KeyCode::Char('a'));
    assert_eq!(dialog(&app).checked_ids().len(), 2);

    press(&mut app, KeyCode::Enter);
    assert!(!dialog(&app).findings[0].checked);
    assert_eq!(dialog(&app).field, BottleneckField::Item(1));
}

#[test]
fn button_navigation_confirm_and_close_work() {
    let mut app = test_app();
    if let Overlay::WinBottlenecks(d) = &mut app.overlay {
        d.field = BottleneckField::FixSelected;
    }
    press(&mut app, KeyCode::Right);
    assert_eq!(dialog(&app).field, BottleneckField::Rescan);
    press(&mut app, KeyCode::Left);
    assert_eq!(dialog(&app).field, BottleneckField::FixSelected);

    press(&mut app, KeyCode::Enter);
    assert_eq!(
        dialog(&app).mode,
        BottleneckMode::Confirm {
            answer: Confirm::No
        }
    );
    press(&mut app, KeyCode::Left);
    assert_eq!(
        dialog(&app).mode,
        BottleneckMode::Confirm {
            answer: Confirm::Yes
        }
    );
    press(&mut app, KeyCode::Char('n'));
    assert_eq!(dialog(&app).mode, BottleneckMode::List);

    press(&mut app, KeyCode::Esc);
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn handler_declines_when_closed() {
    let mut app = test_app();
    app.close_overlay();
    assert!(!super::process(
        &mut app,
        KeyCode::Enter,
        KeyModifiers::NONE
    ));
}

#[test]
fn list_keys_route_navigation_rescans_and_buttons() {
    let mut app = test_app();
    press(&mut app, KeyCode::Down);
    assert_eq!(dialog(&app).field, BottleneckField::Item(1));
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Char('z'));
    assert_eq!(dialog(&app).field, BottleneckField::Item(0));
    for field in [
        BottleneckField::SelectIssues,
        BottleneckField::Rescan,
        BottleneckField::Close,
    ] {
        let mut app = test_app();
        if let Overlay::WinBottlenecks(d) = &mut app.overlay {
            d.field = field;
        }
        press(&mut app, KeyCode::Enter);
        match field {
            BottleneckField::SelectIssues => assert_eq!(dialog(&app).checked_ids().len(), 2),
            BottleneckField::Rescan => {
                press(&mut app, KeyCode::F(5));
                press(&mut app, KeyCode::Char('r'));
                assert_rescan(&app);
                press(&mut app, KeyCode::Esc);
                assert!(matches!(app.overlay, Overlay::None));
            }
            _ => assert!(matches!(app.overlay, Overlay::None)),
        }
    }
}

#[test]
fn confirmation_keys_dismiss_or_confirm_an_empty_selection_safely() {
    let mut app = test_app();
    for code in [KeyCode::Esc, KeyCode::Enter, KeyCode::Char('y')] {
        if let Overlay::WinBottlenecks(d) = &mut app.overlay {
            // An empty confirmation must not queue any system changes.
            d.findings.clear();
            d.mode = BottleneckMode::Confirm {
                answer: Confirm::No,
            };
        }
        press(&mut app, KeyCode::Char('z'));
        assert_eq!(dialog(&app).checked_ids(), []);
        press(&mut app, code);
        assert_eq!(dialog(&app).mode, BottleneckMode::List);
    }
}

#[test]
fn shift_r_rescans_and_ctrl_r_is_ignored() {
    let mut app = test_app();
    assert!(crate::popup::process_popup_input(
        &mut app,
        KeyEvent::new(KeyCode::Char('R'), KeyModifiers::SHIFT)
    ));
    assert!(crate::popup::process_popup_input(
        &mut app,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)
    ));
    assert_rescan(&app);
}

fn assert_rescan(app: &App) {
    #[cfg(windows)]
    assert_eq!(
        dialog(app).mode,
        BottleneckMode::Queued(super::BottleneckWork::Rescan)
    );
    #[cfg(not(windows))]
    assert_eq!(dialog(app).mode, BottleneckMode::List);
}

#[test]
fn fix_and_close_ampersand_hotkeys_work() {
    let mut app = test_app();
    press(&mut app, KeyCode::Char('f'));
    assert!(matches!(dialog(&app).mode, BottleneckMode::Confirm { .. }));
    press(&mut app, KeyCode::Char('n'));
    press(&mut app, KeyCode::Char('c'));
    assert!(matches!(app.overlay, Overlay::None));
}
