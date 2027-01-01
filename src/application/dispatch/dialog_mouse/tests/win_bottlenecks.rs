//! Purpose: Exercise how Windows Performance Bottleneck mouse clicks map to rows and actions.

use super::*;
use crate::models::win_bottlenecks::{
    BottleneckField, BottleneckFinding, BottleneckId, BottleneckMode, BottleneckSeverity, Elevation,
};
use crate::models::WinBottlenecksDialog;
use crate::ops::win_bottlenecks;

fn sample_findings() -> Vec<BottleneckFinding> {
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
    ]
}

fn dialog(app: &App) -> &WinBottlenecksDialog {
    let Overlay::WinBottlenecks(dialog) = &app.overlay else {
        panic!("WinBottlenecks dialog should be open");
    };
    dialog
}

#[test]
fn clicking_a_finding_row_focuses_and_toggles_it_while_headers_and_confirm_are_inert() {
    let mut app = App::new().expect("app");
    win_bottlenecks::open_with(&mut app, sample_findings(), Elevation::Standard);
    for row in [0, 3, usize::MAX] {
        click_dialog_row(&mut app, row);
        assert_eq!(dialog(&app).field, BottleneckField::Item(0));
    }

    click_dialog_row(&mut app, 5);
    assert_eq!(dialog(&app).field, BottleneckField::Item(1));
    assert!(dialog(&app).findings[1].checked);
    win_bottlenecks::request_fix(&mut app);
    click_dialog_row(&mut app, 5);
    assert!(dialog(&app).findings[1].checked);
    assert!(matches!(dialog(&app).mode, BottleneckMode::Confirm { .. }));
}

#[test]
fn button_clicks_select_list_actions_and_map_confirmation_to_yes_and_no() {
    let mut app = App::new().expect("app");
    win_bottlenecks::open_with(&mut app, sample_findings(), Elevation::Standard);
    for (index, field) in [
        BottleneckField::SelectIssues,
        BottleneckField::FixSelected,
        BottleneckField::Rescan,
        BottleneckField::Close,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(code(&mut app, index), KeyCode::Enter);
        assert_eq!(dialog(&app).field, field);
    }
    win_bottlenecks::request_fix(&mut app);
    assert_eq!(code(&mut app, 0), KeyCode::Char('y'));
    assert_eq!(code(&mut app, 1), KeyCode::Char('n'));
    if let Overlay::WinBottlenecks(dialog) = &mut app.overlay {
        dialog.mode = BottleneckMode::Running(crate::models::win_bottlenecks::BottleneckWork::Scan);
    }
    assert_eq!(code(&mut app, 0), KeyCode::Esc);
}
