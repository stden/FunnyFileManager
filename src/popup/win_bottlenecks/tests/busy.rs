//! A read-only scan can close immediately. A confirmed change must finish once.

use super::*;
use crate::models::win_bottlenecks::BottleneckWork;

#[test]
fn f5_queues_one_refresh_without_changing_the_previous_selection() {
    let mut app = test_app();
    let previous = dialog(&app).findings.clone();
    for key in [KeyCode::F(5), KeyCode::F(5), KeyCode::Char('r')] {
        press(&mut app, key);
        assert_rescan(&app);
        assert_eq!(dialog(&app).findings, previous);
    }
}

fn busy(mode: BottleneckMode) -> App {
    let mut app = test_app();
    if let Overlay::WinBottlenecks(dialog) = &mut app.overlay {
        dialog.mode = mode;
    }
    app
}

#[test]
fn applying_fixes_ignores_close_rescan_and_repeat_confirmation() {
    for mode in [
        BottleneckMode::Queued(BottleneckWork::Apply),
        BottleneckMode::Running(BottleneckWork::Apply),
    ] {
        let mut app = busy(mode);
        let before = dialog(&app).clone();
        for key in [
            KeyCode::Esc,
            KeyCode::F(10),
            KeyCode::Char('c'),
            KeyCode::F(5),
            KeyCode::Char('a'),
            KeyCode::Char(' '),
            KeyCode::Char('f'),
            KeyCode::Char('y'),
            KeyCode::Enter,
        ] {
            press(&mut app, key);
            assert_eq!(dialog(&app), &before);
        }
    }
}

#[test]
fn read_only_scans_accept_close_shortcuts_and_ignore_control_c() {
    for mode in [
        BottleneckMode::Queued(BottleneckWork::Scan),
        BottleneckMode::Running(BottleneckWork::Rescan),
    ] {
        for key in [
            KeyCode::Esc,
            KeyCode::F(10),
            KeyCode::Char('c'),
            KeyCode::Char('C'),
        ] {
            let mut app = busy(mode);
            assert!(super::super::process(
                &mut app,
                KeyCode::Char('c'),
                KeyModifiers::CONTROL
            ));
            assert_eq!(dialog(&app).mode, mode);
            press(&mut app, key);
            assert!(matches!(app.overlay, Overlay::None));
        }
    }
}
