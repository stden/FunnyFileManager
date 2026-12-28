//! Purpose: Unit tests for the Windows Performance Bottlenecks operations.

use super::*;
use crate::models::win_bottlenecks::{BottleneckId, BottleneckSeverity, Elevation, FocusDirection};

fn test_app() -> App {
    App::new().expect("app")
}

fn sample_findings() -> Vec<BottleneckFinding> {
    vec![
        BottleneckFinding {
            id: BottleneckId::PowerThrottling,
            severity: BottleneckSeverity::Warning,
            detail: "Balanced plan".to_owned(),
            checked: false,
        },
        BottleneckFinding {
            id: BottleneckId::LowDiskAndTemp,
            severity: BottleneckSeverity::Critical,
            detail: "10% free".to_owned(),
            checked: false,
        },
        BottleneckFinding {
            id: BottleneckId::NtfsLastAccess,
            severity: BottleneckSeverity::Warning,
            detail: "Last-access enabled".to_owned(),
            checked: false,
        },
    ]
}

#[test]
fn open_rescan_and_select_issues_update_dialog_and_status() {
    let mut app = test_app();
    open_with(&mut app, sample_findings(), Elevation::Standard);
    assert_eq!(
        app.status_text(),
        "3 bottleneck(s) found (1 critical, 2 warning)"
    );
    let Overlay::WinBottlenecks(dialog) = &app.overlay else {
        panic!("expected WinBottlenecks overlay");
    };
    assert_eq!(dialog.checked_ids().len(), 2);

    rescan_with(&mut app, || {
        vec![BottleneckFinding {
            id: BottleneckId::PowerThrottling,
            severity: BottleneckSeverity::Healthy,
            detail: "High performance".to_owned(),
            checked: false,
        }]
    });
    assert_eq!(app.status_text(), "No bottlenecks detected");

    open_with(&mut app, sample_findings(), Elevation::Standard);
    select_issues(&mut app);
    assert_eq!(app.status_text(), "Selected 3 bottleneck(s) to fix");
}

#[test]
fn confirm_fix_reports_admin_hint_on_permission_error() {
    let mut app = test_app();
    open_with(&mut app, sample_findings(), Elevation::Standard);
    select_issues(&mut app);
    request_fix(&mut app);
    assert!(matches!(
        current_state(&app),
        Some((
            BottleneckMode::Confirm {
                answer: Confirm::No
            },
            _
        ))
    ));
    toggle_confirm(&mut app);
    confirm_fix_with(&mut app, deny_admin, sample_findings);
    assert!(app
        .status_text()
        .contains("Fixed 2, 1 failed; run as Administrator for [Admin] items"));
    assert!(matches!(
        current_state(&app),
        Some((BottleneckMode::List, _))
    ));
}

fn deny_admin(id: BottleneckId) -> io::Result<()> {
    if id.requires_admin() {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Access is denied.",
        ))
    } else {
        Ok(())
    }
}

#[test]
fn answer_no_dismiss_and_cancel_close_cleanly() {
    let mut app = test_app();
    open_with(&mut app, sample_findings(), Elevation::Administrator);
    request_fix(&mut app);
    dismiss_confirm(&mut app);
    assert!(matches!(
        current_state(&app),
        Some((BottleneckMode::List, _))
    ));

    request_fix(&mut app);
    answer_confirm(&mut app, Confirm::No);
    assert!(matches!(
        current_state(&app),
        Some((BottleneckMode::List, _))
    ));

    request_fix(&mut app);
    confirm_fix(&mut app);
    assert!(matches!(
        current_state(&app),
        Some((BottleneckMode::List, _))
    ));

    cancel(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.status_text(), "Windows bottleneck scanner closed");
}

#[test]
fn empty_selection_refuses_confirm_and_focus_helpers_work() {
    let mut app = test_app();
    open_with(&mut app, Vec::new(), Elevation::Standard);
    request_fix(&mut app);
    assert_eq!(app.status_text(), "No bottlenecks selected");

    open_with(&mut app, sample_findings(), Elevation::Standard);
    space_checked(&mut app);
    toggle_and_advance(&mut app);
    move_focus(&mut app, FocusDirection::Forward);
    assert!(matches!(
        current_state(&app),
        Some((BottleneckMode::List, BottleneckField::Item(2)))
    ));
    rescan(&mut app);
}

#[cfg(not(windows))]
#[test]
fn open_sets_windows_only_status_on_non_windows() {
    let mut app = test_app();
    open(&mut app).expect("open");
    assert!(matches!(app.overlay, Overlay::None));
    assert!(app.status_text().contains("Windows"));
}

mod interactions;
