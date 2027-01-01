//! Purpose: State for the Windows Performance Bottlenecks finder and fixer dialog.

mod catalog;

pub use catalog::{BottleneckId, BottleneckSeverity, BottleneckWork, Elevation, FocusDirection};

use super::Confirm;

/// One scanned bottleneck row with its live measurement and selection state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BottleneckFinding {
    pub id: BottleneckId,
    pub severity: BottleneckSeverity,
    pub detail: String,
    pub checked: bool,
}

impl BottleneckFinding {
    /// Toggles whether this finding is selected for automated fixing.
    pub const fn toggle_checked(&mut self) {
        self.checked = !self.checked;
    }
}

/// Focused control inside the bottleneck checklist screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottleneckField {
    Item(usize),
    SelectIssues,
    FixSelected,
    Rescan,
    Close,
}

/// Current screen inside the Windows Performance Bottlenecks overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottleneckMode {
    List,
    Confirm { answer: Confirm },
    Queued(BottleneckWork),
    Running(BottleneckWork),
}

/// All state owned by the Windows Performance Bottlenecks overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinBottlenecksDialog {
    pub findings: Vec<BottleneckFinding>,
    pub field: BottleneckField,
    pub mode: BottleneckMode,
    pub elevation: Elevation,
    pub summary: String,
}

impl WinBottlenecksDialog {
    /// Builds the dialog from initial scan findings, auto-selecting fixable non-admin issues.
    #[must_use]
    pub fn from_findings(mut findings: Vec<BottleneckFinding>, elevation: Elevation) -> Self {
        for finding in &mut findings {
            finding.checked = finding.severity.is_issue()
                && (!finding.id.requires_admin() || elevation.is_admin());
        }
        let summary = build_summary(&findings);
        let field = first_field(findings.len());
        Self {
            findings,
            field,
            mode: BottleneckMode::List,
            elevation,
            summary,
        }
    }

    /// Replaces scan findings in-place after a rescan or fix while preserving checkmarks where possible.
    pub fn set_findings(&mut self, mut next: Vec<BottleneckFinding>) {
        for item in &mut next {
            let prev = self
                .findings
                .iter()
                .find(|old| old.id == item.id)
                .is_some_and(|old| old.checked);
            item.checked = prev && item.severity.is_issue();
        }
        self.summary = build_summary(&next);
        self.findings = next;
        if let BottleneckField::Item(index) = self.field {
            if index >= self.findings.len() {
                self.field = last_item_or(self.findings.len(), BottleneckField::SelectIssues);
            }
        }
    }

    /// Identifiers of all checked bottleneck rows in display order.
    #[must_use]
    pub fn checked_ids(&self) -> Vec<BottleneckId> {
        self.findings
            .iter()
            .filter(|row| row.checked)
            .map(|row| row.id)
            .collect()
    }

    /// Whether any checked finding requires Administrator rights to fix.
    #[must_use]
    pub fn has_checked_admin(&self) -> bool {
        self.findings
            .iter()
            .any(|row| row.checked && row.id.requires_admin())
    }

    /// Toggles the focused row if a diagnostic item is focused.
    pub fn toggle_focused(&mut self) {
        if let BottleneckField::Item(index) = self.field {
            if let Some(row) = self.findings.get_mut(index) {
                row.toggle_checked();
            }
        }
    }

    /// Selects every Critical/Warning finding and clears Healthy/Unknown rows.
    pub fn select_all_issues(&mut self) {
        for row in &mut self.findings {
            row.checked = row.severity.is_issue();
        }
    }

    /// Moves focus forward or backward across findings and action buttons.
    pub fn advance_field(&mut self, direction: FocusDirection) {
        let count = self.findings.len();
        self.field = match (self.field, direction) {
            (BottleneckField::Item(i), FocusDirection::Forward) if i + 1 < count => {
                BottleneckField::Item(i + 1)
            }
            (BottleneckField::Item(_), FocusDirection::Forward)
            | (BottleneckField::FixSelected, FocusDirection::Backward) => {
                BottleneckField::SelectIssues
            }
            (BottleneckField::SelectIssues, FocusDirection::Forward)
            | (BottleneckField::Rescan, FocusDirection::Backward) => BottleneckField::FixSelected,
            (BottleneckField::FixSelected, FocusDirection::Forward)
            | (BottleneckField::Close, FocusDirection::Backward) => BottleneckField::Rescan,
            (BottleneckField::Rescan, FocusDirection::Forward)
            | (BottleneckField::Item(0), FocusDirection::Backward) => BottleneckField::Close,
            (BottleneckField::Close, FocusDirection::Forward) => first_field(count),
            (BottleneckField::SelectIssues, FocusDirection::Backward) => {
                last_item_or(count, BottleneckField::Close)
            }
            (BottleneckField::Item(i), FocusDirection::Backward) => BottleneckField::Item(i - 1),
        };
    }
}

fn build_summary(findings: &[BottleneckFinding]) -> String {
    let critical = findings
        .iter()
        .filter(|row| row.severity == BottleneckSeverity::Critical)
        .count();
    let warning = findings
        .iter()
        .filter(|row| row.severity == BottleneckSeverity::Warning)
        .count();
    let total = critical + warning;
    if total == 0 {
        "No bottlenecks detected".to_owned()
    } else {
        format!("{total} bottleneck(s) found ({critical} critical, {warning} warning)")
    }
}

const fn first_field(count: usize) -> BottleneckField {
    if count == 0 {
        BottleneckField::SelectIssues
    } else {
        BottleneckField::Item(0)
    }
}

const fn last_item_or(count: usize, fallback: BottleneckField) -> BottleneckField {
    match count.checked_sub(1) {
        Some(last) => BottleneckField::Item(last),
        None => fallback,
    }
}

#[cfg(test)]
mod tests;
