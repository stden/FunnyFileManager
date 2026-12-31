//! Purpose: Dialog view-state enums and aggregate inventory counts for `WinFossDialog`.

use crate::models::Confirm;

use super::types::{AppName, AppStatus, InstalledApp, WingetPackageId};

/// Pending `winget` installation of the selected primary open-source alternative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallTarget {
    pub replaces: AppName,
    pub alternative_name: &'static str,
    pub license: &'static str,
    pub winget_id: WingetPackageId,
}

/// Aggregate classification counts for the current scan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InventoryCounts {
    pub total: usize,
    pub replaceable: usize,
    pub open_source: usize,
    pub other: usize,
}

impl InventoryCounts {
    #[must_use]
    pub fn from_apps(apps: &[InstalledApp]) -> Self {
        let mut counts = Self {
            total: apps.len(),
            ..Self::default()
        };
        for app in apps {
            match app.status {
                AppStatus::Replaceable(_) => counts.replaceable += 1,
                AppStatus::AlreadyOpenSource { .. } => counts.open_source += 1,
                AppStatus::Other => counts.other += 1,
            }
        }
        counts
    }

    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "{} apps scanned: {} replaceable with FOSS, {} already OSS, {} other",
            self.total, self.replaceable, self.open_source, self.other
        )
    }
}

/// Filter applied to the installed-apps list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FossFilter {
    #[default]
    Replaceable,
    OpenSource,
    All,
}

impl FossFilter {
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Replaceable => Self::OpenSource,
            Self::OpenSource => Self::All,
            Self::All => Self::Replaceable,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Replaceable => "Replaceable",
            Self::OpenSource => "OpenSource",
            Self::All => "All",
        }
    }

    #[must_use]
    pub const fn matches(self, status: &AppStatus) -> bool {
        match self {
            Self::Replaceable => matches!(status, AppStatus::Replaceable(_)),
            Self::OpenSource => matches!(status, AppStatus::AlreadyOpenSource { .. }),
            Self::All => true,
        }
    }
}

/// Active screen inside the Windows open-source alternatives dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WinFossMode {
    List,
    Detail,
    ConfirmInstall {
        answer: Confirm,
        target: InstallTarget,
    },
}
