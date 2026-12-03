//! Purpose: State for the Windows Optimizations dialog (`:winopt`).

mod catalog;

pub use catalog::OptimizationId;

use super::Confirm;

/// Observed live state of one optimization on Windows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OptimizationStatus {
    Optimized,
    Default,
    #[default]
    Unknown,
}

impl OptimizationStatus {
    /// Short status tag rendered at the end of each checklist row.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Optimized => "optimized",
            Self::Default => "default",
            Self::Unknown => "unknown",
        }
    }
}

/// One row in the Windows Optimizations checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptimizationRow {
    pub id: OptimizationId,
    pub status: OptimizationStatus,
    pub checked: bool,
}

impl OptimizationRow {
    /// Toggles whether this optimization is selected for Apply/Revert.
    pub const fn toggle_checked(&mut self) {
        self.checked = !self.checked;
    }
}

/// Whether the user confirmed applying optimizations or reverting to defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinOptAction {
    Apply,
    Revert,
}

impl WinOptAction {
    /// Verb used in status messages and confirmation titles.
    #[must_use]
    pub const fn verb(self) -> &'static str {
        match self {
            Self::Apply => "Apply",
            Self::Revert => "Revert",
        }
    }
}

/// Focused control inside the checklist view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinOptField {
    Item(usize),
    SafePreset,
    Apply,
    Revert,
    Cancel,
}

/// Current screen inside the Windows Optimizations overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinOptMode {
    Checklist,
    Confirm {
        action: WinOptAction,
        answer: Confirm,
    },
}

/// All state owned by the Windows Optimizations overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinOptDialog {
    pub rows: Vec<OptimizationRow>,
    pub field: WinOptField,
    pub mode: WinOptMode,
    pub elevated: bool,
}

impl WinOptDialog {
    /// Builds the checklist from live statuses, pre-checking unoptimized safe rows.
    #[must_use]
    pub fn from_statuses(statuses: &[OptimizationStatus], elevated: bool) -> Self {
        let rows = OptimizationId::ALL
            .iter()
            .enumerate()
            .map(|(index, &id)| {
                let status = statuses.get(index).copied().unwrap_or_default();
                let checked = id.safe() && status != OptimizationStatus::Optimized;
                OptimizationRow {
                    id,
                    status,
                    checked,
                }
            })
            .collect();
        Self {
            rows,
            field: WinOptField::Item(0),
            mode: WinOptMode::Checklist,
            elevated,
        }
    }

    /// Replaces the live statuses in-place while preserving existing checkmarks.
    pub fn set_statuses(&mut self, statuses: &[OptimizationStatus]) {
        for (index, row) in self.rows.iter_mut().enumerate() {
            if let Some(&status) = statuses.get(index) {
                row.status = status;
            }
        }
    }

    /// Identifiers of all checked rows in display order.
    #[must_use]
    pub fn checked_ids(&self) -> Vec<OptimizationId> {
        self.rows
            .iter()
            .filter(|row| row.checked)
            .map(|row| row.id)
            .collect()
    }

    /// Whether any checked row requires administrator privileges.
    #[must_use]
    pub fn has_checked_admin(&self) -> bool {
        self.rows
            .iter()
            .any(|row| row.checked && row.id.requires_admin())
    }

    /// Toggles the focused checklist row if an item has focus.
    pub fn toggle_focused(&mut self) {
        if let WinOptField::Item(index) = self.field {
            if let Some(row) = self.rows.get_mut(index) {
                row.toggle_checked();
            }
        }
    }

    /// Selects every Safe-preset item and clears non-safe items.
    pub fn apply_safe_preset(&mut self) {
        for row in &mut self.rows {
            row.checked = row.id.safe();
        }
    }

    /// Moves focus forward or backward across checklist rows and action buttons.
    pub fn advance_field(&mut self, forward: bool) {
        let count = self.rows.len();
        self.field = match (self.field, forward) {
            (WinOptField::Item(i), true) if i + 1 < count => WinOptField::Item(i + 1),
            (WinOptField::Item(_), true) | (WinOptField::Apply, false) => WinOptField::SafePreset,
            (WinOptField::SafePreset, true) | (WinOptField::Revert, false) => WinOptField::Apply,
            (WinOptField::Apply, true) | (WinOptField::Cancel, false) => WinOptField::Revert,
            (WinOptField::Revert, true) | (WinOptField::Item(0), false) => WinOptField::Cancel,
            (WinOptField::Cancel, true) => first_field(count),
            (WinOptField::SafePreset, false) => last_item_or(count, WinOptField::Cancel),
            (WinOptField::Item(i), false) => WinOptField::Item(i - 1),
        };
    }
}

const fn first_field(count: usize) -> WinOptField {
    if count == 0 {
        WinOptField::SafePreset
    } else {
        WinOptField::Item(0)
    }
}

const fn last_item_or(count: usize, fallback: WinOptField) -> WinOptField {
    match count.checked_sub(1) {
        Some(last) => WinOptField::Item(last),
        None => fallback,
    }
}

#[cfg(test)]
mod tests;
