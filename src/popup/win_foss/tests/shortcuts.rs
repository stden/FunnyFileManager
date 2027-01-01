//! Purpose: Cover rescan shortcuts and every key that moves between Yes and No.

use super::*;

fn answer(app: &App) -> Option<Confirm> {
    match current_mode(app) {
        Some(WinFossMode::ConfirmInstall { answer, .. }) => Some(answer),
        _ => None,
    }
}

#[test]
fn each_focus_key_toggles_the_answer_unless_modified() {
    let (_temp, mut app) = sample_app();
    process_popup_input(&mut app, key(KeyCode::Char('i')));
    let mut expected = Confirm::No;
    for code in [
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::Left,
        KeyCode::Right,
    ] {
        process_popup_input(&mut app, KeyEvent::new(code, KeyModifiers::CONTROL));
        assert_eq!(answer(&app), Some(expected), "Ctrl+{code:?}");
        process_popup_input(&mut app, key(code));
        expected = expected.toggled();
        assert_eq!(answer(&app), Some(expected), "{code:?}");
    }
}

#[test]
fn rescan_keys_keep_the_dialog_open_and_refresh_on_windows() {
    for code in [KeyCode::F(5), KeyCode::Char('r')] {
        let (_temp, mut app) = sample_app();
        app.set_status(crate::status::Status::CommandOutput("before".to_owned()));
        process_popup_input(&mut app, key(code));
        assert_eq!(current_mode(&app), Some(WinFossMode::List));
        if cfg!(windows) {
            assert!(app.status_text().contains("apps scanned"), "{code:?}");
        } else {
            assert_eq!(app.status_text(), "before");
        }
    }
}
