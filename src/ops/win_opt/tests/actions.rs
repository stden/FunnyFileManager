//! Purpose: Exercise confirmation guards and command/menu entry points for the Windows Optimizations panel.

use super::*;

#[test]
fn menu_and_command_open_the_platform_specific_optimization_view() {
    let mut app = test_app();
    crate::ops::execute_command(&mut app, "winopt").expect("winopt command");
    assert_eq!(current_state(&app).is_some(), cfg!(windows));
    app.close_overlay();

    crate::ops::menu::execute(&mut app, crate::menu::MenuCommand::WindowsOptimizations);
    assert_eq!(current_state(&app).is_some(), cfg!(windows));
    if cfg!(windows) {
        refresh(&mut app);
        assert_eq!(app.status_text(), "Refreshed Windows optimization statuses");
    }
}

#[test]
fn overlay_actions_require_an_open_checklist_or_confirmation() {
    let mut app = test_app();
    apply_safe_preset(&mut app);
    request_action(&mut app, WinOptAction::Apply);
    refresh_with(&mut app, |_| OptimizationStatus::Unknown);
    assert!(current_state(&app).is_none());
    confirm_without_changes(&mut app);
    space_checked(&mut app);
    toggle_and_advance(&mut app);
    move_focus(&mut app, false);
    toggle_confirm(&mut app);
    dismiss_confirm(&mut app);
    answer_confirm(&mut app, Confirm::No);
    assert!(matches!(app.overlay, Overlay::None));

    open_with(&mut app, |_| OptimizationStatus::Optimized, false);
    confirm_without_changes(&mut app);
    toggle_confirm(&mut app);
    answer_confirm(&mut app, Confirm::No);
    request_action(&mut app, WinOptAction::Apply);
    assert_eq!(app.status_text(), "No optimizations selected");
    assert!(matches!(
        current_state(&app),
        Some((WinOptMode::Checklist, _))
    ));
}

#[test]
fn checklist_actions_cannot_change_focus_or_selection_during_confirmation() {
    let mut app = test_app();
    open_with(&mut app, |_| OptimizationStatus::Default, false);
    request_action(&mut app, WinOptAction::Apply);
    let state = current_state(&app);
    space_checked(&mut app);
    toggle_and_advance(&mut app);
    move_focus(&mut app, true);
    assert_eq!(current_state(&app), state);
    let Overlay::WinOpt(dialog) = &app.overlay else {
        panic!("Windows Optimizations dialog should be open");
    };
    assert_eq!(dialog.checked_ids().len(), 5);
}

fn confirm_without_changes(app: &mut App) {
    confirm_with(
        app,
        |_| panic!("unexpected apply"),
        |_| panic!("unexpected revert"),
        |_| panic!("unexpected probe"),
    );
}

#[test]
fn declining_confirmation_dismisses_it_without_running_any_backend() {
    let mut app = test_app();
    open_with(&mut app, |_| OptimizationStatus::Default, false);
    request_action(&mut app, WinOptAction::Apply);
    confirm_without_changes(&mut app);
    assert_eq!(
        current_state(&app),
        Some((WinOptMode::Checklist, WinOptField::Item(0)))
    );
}

#[test]
fn failures_in_an_elevated_session_report_the_first_command_error() {
    let mut app = test_app();
    open_with(&mut app, |_| OptimizationStatus::Default, true);
    request_action(&mut app, WinOptAction::Apply);
    toggle_confirm(&mut app);
    confirm_with(
        &mut app,
        |id| Err(io::Error::other(id.title())),
        |_| panic!("unexpected revert"),
        |_| OptimizationStatus::Unknown,
    );
    assert_eq!(
        app.status_text(),
        "Applied 0, 5 failed: Enable Windows Game Mode"
    );
}

#[cfg(windows)]
#[test]
fn confirmed_apply_and_revert_dispatch_through_the_windows_runner() {
    use std::os::windows::process::ExitStatusExt;
    use std::process::{ExitStatus, Output};

    for action in [WinOptAction::Apply, WinOptAction::Revert] {
        let mut app = test_app();
        open_with(&mut app, |_| OptimizationStatus::Default, false);
        request_action(&mut app, action);
        toggle_confirm(&mut app);
        apply::confirm_windows(&mut app, |_, _| {
            Ok(Output {
                status: ExitStatus::from_raw(0),
                stdout: Vec::new(),
                stderr: Vec::new(),
            })
        });
        let expected = match action {
            WinOptAction::Apply => "Applied",
            WinOptAction::Revert => "Reverted",
        };
        assert_eq!(app.status_text(), format!("{expected} 5 optimization(s)"));
    }
}
