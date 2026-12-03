//! Purpose: Rendering tests for the Windows Optimizations dialog.

use ratatui::Terminal;

use crate::models::win_opt::{
    OptimizationId, OptimizationStatus, WinOptAction, WinOptField, WinOptMode,
};
use crate::models::{App, Confirm, Overlay};
use crate::ops::win_opt::open_with;
use crate::test_support::{buffer_text, WritableTestBackend};

fn draw(app: &mut App) -> Terminal<WritableTestBackend> {
    let mut terminal = Terminal::new(WritableTestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| crate::ui::ui(frame, app)).unwrap();
    terminal
}

#[test]
fn checklist_renders_title_privilege_banner_rows_and_buttons() {
    let mut app = App::new().expect("app");
    open_with(
        &mut app,
        |id| match id {
            OptimizationId::GameMode => OptimizationStatus::Optimized,
            _ => OptimizationStatus::Default,
        },
        false,
    );

    let terminal = draw(&mut app);
    let text = buffer_text(&terminal);
    for expected in [
        "Windows Optimizations",
        "Performance & Power  (Space: toggle, F5: refresh)",
        "Session: Standard user — [Admin] tweaks need elevation",
        "[ ] High Performance power plan  [default]",
        "[ ] Enable Windows Game Mode  [optimized]",
        "[ ] Hardware-accelerated GPU scheduling [Admin]  [default]",
        "Safe preset",
        "Apply",
        "Revert",
        "Cancel",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
}

#[test]
fn confirm_screen_lists_checked_items_and_admin_note() {
    let mut app = App::new().expect("app");
    open_with(&mut app, |_| OptimizationStatus::Default, false);
    if let Overlay::WinOpt(dialog) = &mut app.overlay {
        dialog.field = WinOptField::Apply;
        dialog.rows[6].checked = true;
        dialog.mode = WinOptMode::Confirm {
            action: WinOptAction::Apply,
            answer: Confirm::No,
        };
    }

    let terminal = draw(&mut app);
    let text = buffer_text(&terminal);
    for expected in [
        "Apply Windows Optimizations",
        "Apply the selected Windows optimizations?",
        "Enable Windows Game Mode",
        "Note: [Admin] items require Administrator rights.",
        "Yes",
        "No",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
}

#[test]
fn elevated_revert_explains_that_values_are_reset_to_presets() {
    let mut app = App::new().expect("app");
    open_with(&mut app, |_| OptimizationStatus::Default, true);
    let terminal = draw(&mut app);
    assert!(buffer_text(&terminal).contains("Administrator — all tweaks available"));
    if let Overlay::WinOpt(dialog) = &mut app.overlay {
        dialog.mode = WinOptMode::Confirm {
            action: WinOptAction::Revert,
            answer: Confirm::Yes,
        };
    }
    let terminal = draw(&mut app);
    let text = buffer_text(&terminal);
    assert!(text.contains("Revert Windows Optimizations"));
    assert!(text.contains("Preset values replace any custom settings."));
}
