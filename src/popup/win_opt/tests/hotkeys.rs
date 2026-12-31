//! Purpose: Hotkey edge-case tests for the Windows Optimizations overlay.

use super::*;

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
