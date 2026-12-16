//! Purpose: Keyboard tests for the Windows Performance Bottlenecks overlay.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::models::win_bottlenecks::{
    BottleneckField, BottleneckFinding, BottleneckId, BottleneckMode, BottleneckSeverity,
};
use crate::models::{App, Confirm, Overlay};
use crate::ops::win_bottlenecks::open_with;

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
        false,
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
