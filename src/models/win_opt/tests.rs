//! Purpose: Unit tests for the Windows Optimizations model and catalog.

use super::*;

#[test]
fn safe_preset_checks_only_safe_items_and_preserves_order() {
    let statuses = vec![OptimizationStatus::Optimized; OptimizationId::ALL.len()];
    let mut dialog = WinOptDialog::from_statuses(&statuses, false);
    assert_eq!(dialog.checked_ids(), []);

    dialog.apply_safe_preset();
    let checked = dialog.checked_ids();
    assert_eq!(checked.len(), 5);
    assert!(!checked.contains(&OptimizationId::PowerPlan));
    assert!(!checked.contains(&OptimizationId::HardwareGpuScheduling));
    assert!(!dialog.has_checked_admin());
}

#[test]
fn initial_selection_checks_only_unoptimized_safe_items() {
    let mut statuses = vec![OptimizationStatus::Default; OptimizationId::ALL.len()];
    statuses[1] = OptimizationStatus::Optimized;
    let dialog = WinOptDialog::from_statuses(&statuses, true);

    let checked = dialog.checked_ids();
    assert!(!checked.contains(&OptimizationId::PowerPlan));
    assert!(!checked.contains(&OptimizationId::GameMode));
    assert!(!checked.contains(&OptimizationId::HardwareGpuScheduling));
    assert_eq!(checked.len(), 4);
}

#[test]
fn focus_traversal_cycles_items_and_all_four_buttons() {
    let mut dialog = WinOptDialog::from_statuses(&[], false);
    let last = OptimizationId::ALL.len() - 1;
    dialog.field = WinOptField::Item(last);

    let forward = [
        WinOptField::SafePreset,
        WinOptField::Apply,
        WinOptField::Revert,
        WinOptField::Cancel,
        WinOptField::Item(0),
    ];
    for expected in forward {
        dialog.advance_field(true);
        assert_eq!(dialog.field, expected);
    }

    for expected in [
        WinOptField::Cancel,
        WinOptField::Revert,
        WinOptField::Apply,
        WinOptField::SafePreset,
        WinOptField::Item(last),
    ] {
        dialog.advance_field(false);
        assert_eq!(dialog.field, expected);
    }
}

#[test]
fn set_statuses_updates_rows_without_clearing_user_checkmarks() {
    let mut dialog = WinOptDialog::from_statuses(&[OptimizationStatus::Default; 7], false);
    dialog.rows[6].checked = true;
    assert!(dialog.has_checked_admin());

    dialog.set_statuses(&[OptimizationStatus::Optimized; 7]);
    assert!(dialog
        .rows
        .iter()
        .all(|row| row.status == OptimizationStatus::Optimized));
    assert!(dialog.rows[6].checked);
}

#[test]
fn toggle_focused_flips_only_when_row_has_focus() {
    let mut dialog = WinOptDialog::from_statuses(&[OptimizationStatus::Default; 7], false);
    assert!(!dialog.rows[0].checked);
    dialog.toggle_focused();
    assert!(dialog.rows[0].checked);
    dialog.field = WinOptField::Apply;
    dialog.toggle_focused();
    assert!(dialog.rows[0].checked);
}

#[test]
fn partial_status_refresh_keeps_the_rest_and_backwards_focus_returns_to_prior_item() {
    let mut dialog = WinOptDialog::from_statuses(&[OptimizationStatus::Default; 7], false);
    dialog.set_statuses(&[OptimizationStatus::Optimized]);
    assert_eq!(dialog.rows[0].status, OptimizationStatus::Optimized);
    assert_eq!(dialog.rows[1].status, OptimizationStatus::Default);

    dialog.field = WinOptField::Item(1);
    dialog.advance_field(false);
    assert_eq!(dialog.field, WinOptField::Item(0));
}

#[test]
fn focus_and_toggle_are_safe_with_no_rows() {
    let mut dialog = WinOptDialog::from_statuses(&[], false);
    dialog.rows.clear();
    dialog.toggle_focused();
    assert_eq!(dialog.checked_ids(), []);

    dialog.field = WinOptField::Cancel;
    dialog.advance_field(true);
    assert_eq!(dialog.field, WinOptField::SafePreset);
    dialog.advance_field(false);
    assert_eq!(dialog.field, WinOptField::Cancel);
}

#[test]
fn catalog_titles_and_status_labels_are_non_empty() {
    for id in OptimizationId::ALL {
        assert_ne!(id.title(), "");
    }
    assert_eq!(OptimizationStatus::Optimized.label(), "optimized");
    assert_eq!(OptimizationStatus::Default.label(), "default");
    assert_eq!(OptimizationStatus::Unknown.label(), "unknown");
    assert_eq!(WinOptAction::Apply.verb(), "Apply");
    assert_eq!(WinOptAction::Revert.verb(), "Revert");
}
