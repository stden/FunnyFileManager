//! Purpose: Exercise how Windows Optimization mouse clicks map to rows and actions.

use super::*;
use crate::models::win_opt::{
    OptimizationStatus, WinOptAction, WinOptDialog, WinOptField, WinOptMode,
};
use crate::ops::win_opt;

fn dialog(app: &App) -> &WinOptDialog {
    let Overlay::WinOpt(dialog) = &app.overlay else {
        panic!("Windows Optimizations dialog should be open");
    };
    dialog
}

#[test]
fn clicking_a_checklist_row_focuses_it_but_headers_and_confirm_rows_are_inert() {
    let mut app = App::new().expect("app");
    win_opt::open_with(&mut app, |_| OptimizationStatus::Default, false);
    for row in [2, usize::MAX] {
        click_dialog_row(&mut app, row);
        assert_eq!(dialog(&app).field, WinOptField::Item(0));
    }

    click_dialog_row(&mut app, 4);
    assert_eq!(dialog(&app).field, WinOptField::Item(1));
    assert!(!dialog(&app).rows[1].checked);
    win_opt::request_action(&mut app, WinOptAction::Apply);
    click_dialog_row(&mut app, 4);
    assert!(!dialog(&app).rows[1].checked);
    assert!(matches!(dialog(&app).mode, WinOptMode::Confirm { .. }));
}

#[test]
fn button_clicks_select_checklist_actions_and_map_confirmation_to_yes_and_no() {
    let mut app = App::new().expect("app");
    win_opt::open_with(&mut app, |_| OptimizationStatus::Default, false);
    for (index, field) in [
        WinOptField::SafePreset,
        WinOptField::Apply,
        WinOptField::Revert,
        WinOptField::Cancel,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(code(&mut app, index), KeyCode::Enter);
        assert_eq!(dialog(&app).field, field);
    }
    win_opt::request_action(&mut app, WinOptAction::Apply);
    assert_eq!(code(&mut app, 0), KeyCode::Char('y'));
    assert_eq!(code(&mut app, 1), KeyCode::Char('n'));
}
