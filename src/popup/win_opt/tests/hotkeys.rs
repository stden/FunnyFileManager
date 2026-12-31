//! Additional hotkey tests for Windows Optimizations overlay.

use super::*;

#[test]
fn shift_s_applies_safe_preset_and_ctrl_s_is_ignored() {
    let mut app = test_app();
    assert!(crate::popup::process_popup_input(
        &mut app,
        KeyEvent::new(KeyCode::Char('S'), KeyModifiers::SHIFT)
    ));
    assert!(crate::popup::process_popup_input(
        &mut app,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)
    ));
    assert_eq!(dialog(&app).mode, WinOptMode::Checklist);
}

#[test]
fn apply_revert_and_cancel_hotkeys_work() {
    let mut app = test_app();
    for (key, expected) in [('a', WinOptAction::Apply), ('r', WinOptAction::Revert)] {
        press(&mut app, KeyCode::Char(key));
        assert!(matches!(
            dialog(&app).mode,
            WinOptMode::Confirm { action, .. } if action == expected
        ));
        press(&mut app, KeyCode::Esc);
    }
    press(&mut app, KeyCode::Char('c'));
    assert!(matches!(app.overlay, Overlay::None));
}
