//! Purpose: Dialog state, filtering, sorting, and cursor navigation for `win_foss`.

mod catalog;
mod catalog_alts;
mod catalog_more;
mod catalog_third_party;
mod oss_rules;
mod state;
mod types;

pub use catalog::classify;
pub use state::{FossFilter, InstallTarget, InventoryCounts, WinFossMode};
pub use types::{
    AppCategory, AppName, AppSource, AppStatus, FossAlternative, FossMatch, InstalledApp,
    WingetPackageId,
};

use std::ops::Range;

use super::{RowCursor, RowMotion};

/// Overlay state for the Windows Installed Apps & open-source alternatives advisor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinFossDialog {
    pub apps: Vec<InstalledApp>,
    pub counts: InventoryCounts,
    pub filter: FossFilter,
    pub cursor: RowCursor,
    pub mode: WinFossMode,
    pub summary: String,
}

impl WinFossDialog {
    /// Maximum visible application rows inside the modal list viewport.
    pub const VISIBLE_ROWS: usize = 8;

    /// Builds a sorted dialog, defaulting to `Replaceable` when any matches exist.
    #[must_use]
    pub fn from_apps(mut apps: Vec<InstalledApp>) -> Self {
        sort_apps(&mut apps);
        let counts = InventoryCounts::from_apps(&apps);
        let filter = if counts.replaceable > 0 {
            FossFilter::Replaceable
        } else {
            FossFilter::All
        };
        let summary = counts.summary();
        Self {
            apps,
            counts,
            filter,
            cursor: RowCursor::TOP,
            mode: WinFossMode::List,
            summary,
        }
    }

    /// Replaces the scanned inventory while preserving the active filter where valid.
    pub fn set_apps(&mut self, mut apps: Vec<InstalledApp>) {
        sort_apps(&mut apps);
        self.counts = InventoryCounts::from_apps(&apps);
        self.summary = self.counts.summary();
        self.apps = apps;
        let visible_len = self.visible_indices().len();
        self.cursor = RowCursor::at(self.cursor.index(), visible_len);
        self.mode = WinFossMode::List;
    }

    /// Indices into `self.apps` matching the active filter.
    #[must_use]
    pub fn visible_indices(&self) -> Vec<usize> {
        self.apps
            .iter()
            .enumerate()
            .filter_map(|(idx, app)| self.filter.matches(&app.status).then_some(idx))
            .collect()
    }

    /// Viewport range over [`Self::visible_indices`] centered around the cursor.
    #[must_use]
    pub fn visible_window(&self) -> Range<usize> {
        let len = self.visible_indices().len();
        let height = Self::VISIBLE_ROWS;
        let start = self
            .cursor
            .index()
            .saturating_sub(height / 2)
            .min(len.saturating_sub(height));
        start..start.saturating_add(height).min(len)
    }

    /// Currently highlighted installed application under the active filter.
    #[must_use]
    pub fn selected_app(&self) -> Option<&InstalledApp> {
        let visible = self.visible_indices();
        let app_index = *visible.get(self.cursor.index())?;
        self.apps.get(app_index)
    }

    /// Primary `winget` installation target for the highlighted item, if available.
    #[must_use]
    pub fn selected_install_target(&self) -> Option<InstallTarget> {
        let app = self.selected_app()?;
        let AppStatus::Replaceable(matched) = app.status else {
            return None;
        };
        let winget_id = matched.primary.winget_id?;
        Some(InstallTarget {
            replaces: app.name.clone(),
            alternative_name: matched.primary.name,
            license: matched.primary.license,
            winget_id,
        })
    }

    /// Moves the list cursor by `motion`, clamped to visible rows.
    pub fn move_cursor(&mut self, motion: RowMotion) {
        let len = self.visible_indices().len();
        self.cursor = self.cursor.moved(motion, len);
    }

    /// Selects a specific visible row index, clamped to visible rows.
    pub fn select_visible(&mut self, visible_index: usize) {
        let len = self.visible_indices().len();
        self.cursor = RowCursor::at(visible_index, len);
    }

    /// Cycles the active filter and returns the cursor to the first visible row.
    pub fn cycle_filter(&mut self) {
        self.filter = self.filter.next();
        self.cursor = RowCursor::TOP;
    }
}

fn sort_apps(apps: &mut [InstalledApp]) {
    apps.sort_by(|left, right| {
        left.status
            .rank()
            .cmp(&right.status.rank())
            .then_with(|| {
                left.name
                    .as_str()
                    .to_ascii_lowercase()
                    .cmp(&right.name.as_str().to_ascii_lowercase())
            })
            .then_with(|| left.name.cmp(&right.name))
    });
}

#[cfg(test)]
mod tests;
