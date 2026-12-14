//! Purpose: Unit tests for Windows optimization parsers and operations.

use super::parse::{
    evaluate_reg_status, parse_active_power_scheme, parse_reg_dword, parse_reg_sz, BALANCED_GUID,
};
use super::*;

mod actions;
mod registry;

fn test_app() -> App {
    App::new().expect("app")
}

#[test]
fn parses_power_scheme_guids_case_insensitively() {
    let high = "Power Scheme GUID: 8C5E7FDA-E8BF-4A96-9A85-A6E23A8C635C  (High performance)";
    let ultimate =
        "Power Scheme GUID: e9a42b02-d5df-448d-aa00-03f14749eb61  (Ultimate Performance)";
    let balanced = format!("Power Scheme GUID: {BALANCED_GUID}  (Balanced)");
    assert_eq!(
        parse_active_power_scheme(high),
        OptimizationStatus::Optimized
    );
    assert_eq!(
        parse_active_power_scheme(ultimate),
        OptimizationStatus::Optimized
    );
    assert_eq!(
        parse_active_power_scheme(&balanced),
        OptimizationStatus::Default
    );
    assert_eq!(
        parse_active_power_scheme("not a guid"),
        OptimizationStatus::Unknown
    );
}

#[test]
fn parses_registry_dword_and_sz_outputs() {
    let dword = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\GameBar\r\n    AutoGameModeEnabled    REG_DWORD    0x1\r\n";
    assert_eq!(parse_reg_dword(dword, "AutoGameModeEnabled"), Some(1));
    assert_eq!(
        evaluate_reg_status(OptimizationId::GameMode, Some(dword)),
        OptimizationStatus::Optimized
    );
    assert_eq!(
        evaluate_reg_status(OptimizationId::GameMode, None),
        OptimizationStatus::Default
    );

    let sz = "HKEY_CURRENT_USER\\Control Panel\\Desktop\r\n    MenuShowDelay    REG_SZ    50\r\n";
    assert_eq!(parse_reg_sz(sz, "MenuShowDelay"), Some("50"));
    assert_eq!(
        evaluate_reg_status(OptimizationId::MenuShowDelay, Some(sz)),
        OptimizationStatus::Optimized
    );

    let slow_sz =
        "HKEY_CURRENT_USER\\Control Panel\\Desktop\r\n    MenuShowDelay    REG_SZ    400\r\n";
    assert_eq!(
        evaluate_reg_status(OptimizationId::MenuShowDelay, Some(slow_sz)),
        OptimizationStatus::Default
    );
}

#[test]
fn open_refresh_and_safe_preset_update_dialog_and_status() {
    let mut app = test_app();
    open_with(&mut app, |_| OptimizationStatus::Default, false);
    let Overlay::WinOpt(dialog) = &app.overlay else {
        panic!("expected WinOpt overlay");
    };
    assert_eq!(dialog.checked_ids().len(), 5);

    refresh_with(&mut app, |id| match id {
        OptimizationId::GameMode => OptimizationStatus::Optimized,
        _ => OptimizationStatus::Default,
    });
    assert_eq!(app.status_text(), "Refreshed Windows optimization statuses");

    let Overlay::WinOpt(dialog) = &app.overlay else {
        panic!("expected WinOpt overlay");
    };
    assert_eq!(dialog.rows[1].status, OptimizationStatus::Optimized);

    apply_safe_preset(&mut app);
    assert_eq!(app.status_text(), "Safe preset selected (5 items)");
}

#[test]
fn confirm_apply_reports_admin_hint_on_failure() {
    let mut app = test_app();
    open_with(&mut app, |_| OptimizationStatus::Default, false);
    if let Overlay::WinOpt(dialog) = &mut app.overlay {
        dialog.rows[6].checked = true;
    }
    request_action(&mut app, WinOptAction::Apply);
    assert!(matches!(
        current_state(&app),
        Some((
            WinOptMode::Confirm {
                action: WinOptAction::Apply,
                answer: Confirm::No
            },
            _
        ))
    ));
    toggle_confirm(&mut app);
    confirm_with(&mut app, deny_admin, |_| Ok(()), probe_non_admin);
    assert!(app
        .status_text()
        .contains("Applied 5, 1 failed; run as Administrator for [Admin] items"));
    assert!(matches!(
        current_state(&app),
        Some((WinOptMode::Checklist, _))
    ));
}

fn deny_admin(id: OptimizationId) -> io::Result<()> {
    if id.requires_admin() {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Access is denied.",
        ))
    } else {
        Ok(())
    }
}

fn probe_non_admin(id: OptimizationId) -> OptimizationStatus {
    if id.requires_admin() {
        OptimizationStatus::Default
    } else {
        OptimizationStatus::Optimized
    }
}

#[test]
fn confirm_revert_resets_to_default() {
    let mut app = test_app();
    open_with(&mut app, |_| OptimizationStatus::Optimized, true);
    if let Overlay::WinOpt(dialog) = &mut app.overlay {
        dialog.rows[0].checked = true;
        dialog.rows[1].checked = true;
    }
    request_action(&mut app, WinOptAction::Revert);
    toggle_confirm(&mut app);
    confirm_with(
        &mut app,
        |_| Ok(()),
        |_| Ok(()),
        |_| OptimizationStatus::Default,
    );
    assert_eq!(app.status_text(), "Reverted 2 optimization(s)");
}

#[test]
fn answer_no_and_dismiss_return_to_checklist_without_running_backend() {
    let mut app = test_app();
    open_with(&mut app, |_| OptimizationStatus::Default, false);
    request_action(&mut app, WinOptAction::Apply);
    dismiss_confirm(&mut app);
    assert!(matches!(
        current_state(&app),
        Some((WinOptMode::Checklist, _))
    ));

    request_action(&mut app, WinOptAction::Apply);
    answer_confirm(&mut app, Confirm::No);
    assert!(matches!(
        current_state(&app),
        Some((WinOptMode::Checklist, _))
    ));

    request_action(&mut app, WinOptAction::Revert);
    confirm_selected(&mut app);
    assert!(matches!(
        current_state(&app),
        Some((WinOptMode::Checklist, _))
    ));
}

#[cfg(not(windows))]
#[test]
fn open_sets_windows_only_status_on_non_windows() {
    let mut app = test_app();
    open(&mut app).expect("open");
    assert!(matches!(app.overlay, Overlay::None));
    assert!(app.status_text().contains("Windows"));
}
