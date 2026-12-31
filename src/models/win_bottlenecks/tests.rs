//! Purpose: Unit tests for the Windows Performance Bottlenecks model and catalog.

use super::*;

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
            detail: "8% free".to_owned(),
            checked: false,
        },
        BottleneckFinding {
            id: BottleneckId::MemoryPressure,
            severity: BottleneckSeverity::Healthy,
            detail: "42% used".to_owned(),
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
fn initial_selection_skips_admin_items_when_standard_user() {
    let dialog = WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Standard);
    assert_eq!(
        dialog.checked_ids(),
        vec![BottleneckId::PowerThrottling, BottleneckId::LowDiskAndTemp]
    );
    assert!(!dialog.has_checked_admin());
    assert_eq!(
        dialog.summary,
        "3 bottleneck(s) found (1 critical, 2 warning)"
    );
}

#[test]
fn select_all_issues_includes_admin_items_and_skips_healthy() {
    let mut dialog = WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Standard);
    dialog.select_all_issues();
    assert_eq!(
        dialog.checked_ids(),
        vec![
            BottleneckId::PowerThrottling,
            BottleneckId::LowDiskAndTemp,
            BottleneckId::NtfsLastAccess,
        ]
    );
    assert!(dialog.has_checked_admin());
}

#[test]
fn elevated_auto_selects_all_issues_and_healthy_reports_clean_summary() {
    let dialog = WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Administrator);
    assert_eq!(dialog.checked_ids().len(), 3);

    let healthy = vec![BottleneckFinding {
        id: BottleneckId::PowerThrottling,
        severity: BottleneckSeverity::Healthy,
        detail: "High Performance".to_owned(),
        checked: false,
    }];
    let clean = WinBottlenecksDialog::from_findings(healthy, Elevation::Standard);
    assert_eq!(clean.summary, "No bottlenecks detected");
    assert_eq!(clean.checked_ids(), []);
}

#[test]
fn set_findings_unchecks_resolved_items_and_updates_summary() {
    let mut dialog =
        WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Administrator);
    let updated = vec![
        BottleneckFinding {
            id: BottleneckId::PowerThrottling,
            severity: BottleneckSeverity::Healthy,
            detail: "High Performance".to_owned(),
            checked: false,
        },
        BottleneckFinding {
            id: BottleneckId::LowDiskAndTemp,
            severity: BottleneckSeverity::Critical,
            detail: "8% free".to_owned(),
            checked: false,
        },
    ];
    dialog.set_findings(updated);
    assert_eq!(dialog.checked_ids(), vec![BottleneckId::LowDiskAndTemp]);
    assert_eq!(
        dialog.summary,
        "1 bottleneck(s) found (1 critical, 0 warning)"
    );
}

#[test]
fn set_findings_clamps_focus_when_list_shrinks() {
    let mut dialog =
        WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Administrator);
    dialog.field = BottleneckField::Item(3);
    dialog.set_findings(vec![BottleneckFinding {
        id: BottleneckId::PowerThrottling,
        severity: BottleneckSeverity::Healthy,
        detail: "OK".to_owned(),
        checked: false,
    }]);
    assert_eq!(dialog.field, BottleneckField::Item(0));
    dialog.set_findings(Vec::new());
    assert_eq!(dialog.field, BottleneckField::SelectIssues);
}

#[test]
fn toggle_focused_only_changes_focused_row() {
    let mut dialog = WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Standard);
    assert!(dialog.findings[0].checked);
    dialog.toggle_focused();
    assert!(!dialog.findings[0].checked);

    dialog.field = BottleneckField::FixSelected;
    dialog.toggle_focused();
    assert!(!dialog.findings[0].checked);
}

#[test]
fn focus_traversal_cycles_both_directions_and_empty_dialog() {
    let mut dialog = WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Standard);
    dialog.field = BottleneckField::Item(3);
    for expected in [
        BottleneckField::SelectIssues,
        BottleneckField::FixSelected,
        BottleneckField::Rescan,
        BottleneckField::Close,
        BottleneckField::Item(0),
    ] {
        dialog.advance_field(FocusDirection::Forward);
        assert_eq!(dialog.field, expected);
    }
    for expected in [
        BottleneckField::Close,
        BottleneckField::Rescan,
        BottleneckField::FixSelected,
        BottleneckField::SelectIssues,
        BottleneckField::Item(3),
        BottleneckField::Item(2),
    ] {
        dialog.advance_field(FocusDirection::Backward);
        assert_eq!(dialog.field, expected);
    }
    let mut empty = WinBottlenecksDialog::from_findings(Vec::new(), Elevation::Standard);
    assert_eq!(empty.field, BottleneckField::SelectIssues);
    empty.advance_field(FocusDirection::Backward);
    assert_eq!(empty.field, BottleneckField::Close);
    empty.advance_field(FocusDirection::Forward);
    assert_eq!(empty.field, BottleneckField::SelectIssues);
}

#[test]
fn catalog_and_severity_labels_are_non_empty() {
    assert_eq!(Elevation::from_elevated(true), Elevation::Administrator);
    assert_eq!(Elevation::from_elevated(false), Elevation::Standard);
    assert!(Elevation::Administrator.is_admin());
    assert!(!Elevation::Standard.is_admin());
    assert_eq!(BottleneckId::ALL.len(), 7);
    for id in BottleneckId::ALL {
        assert_ne!(id.title(), "");
    }
    assert_eq!(BottleneckSeverity::Critical.label(), "CRITICAL");
    assert_eq!(BottleneckSeverity::Warning.label(), "WARNING");
    assert_eq!(BottleneckSeverity::Healthy.label(), "OK");
    assert_eq!(BottleneckSeverity::Unknown.label(), "UNKNOWN");
    assert!(BottleneckSeverity::Critical.is_issue());
    assert!(BottleneckSeverity::Warning.is_issue());
    assert!(!BottleneckSeverity::Healthy.is_issue());
    assert!(!BottleneckSeverity::Unknown.is_issue());
}

#[test]
fn set_findings_keeps_item_focus_when_index_stays_in_range() {
    let mut dialog = WinBottlenecksDialog::from_findings(sample_findings(), Elevation::Standard);
    dialog.field = BottleneckField::Item(0);
    dialog.set_findings(sample_findings());
    assert_eq!(dialog.field, BottleneckField::Item(0));
    dialog.field = BottleneckField::Close;
    dialog.set_findings(sample_findings());
    assert_eq!(dialog.field, BottleneckField::Close);
}
