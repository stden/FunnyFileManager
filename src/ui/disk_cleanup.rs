//! Purpose: Draws the Disk Cleanup checklist dialog (`:cleanup`).
//!
//! Each candidate is a checkbox row. Rows that do not exist on disk are dimmed
//! and non-interactive, matching Far's own pattern for disabled controls.

use std::path::{Path, PathBuf};

use ratatui::Frame;

use super::dialog::{self, Button, Ground, Row};
use crate::models::{
    CandidateState, CleanupCandidate, CleanupField, CleanupKind, DiskCleanupDialog,
};
use crate::mouse::DialogMouse;
use crate::scroll::visible_window;

pub(super) fn render(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    dialog_state: &DiskCleanupDialog,
) {
    // Build one label string per candidate, owning the String so Row can
    // borrow it as &str within the same scope.
    let labels: Vec<String> = dialog_state.candidates.iter().map(row_text).collect();

    let mut rows: Vec<Row<'_>> = labels
        .iter()
        .zip(&dialog_state.candidates)
        .enumerate()
        .map(|(idx, (label, candidate))| Row::Checkbox {
            label: label.as_str(),
            checked: candidate.is_checked(),
            focused: dialog_state.field == CleanupField::Item(idx),
            enabled: candidate.exists(),
        })
        .collect();

    rows.push(Row::Divider);

    let buttons = [
        Button::new("&Clean up")
            .default_button()
            .focused(dialog_state.field == CleanupField::Run),
        Button::new("&Cancel").focused(dialog_state.field == CleanupField::Cancel),
    ];

    render_checklist(f, tracker, dialog_state, &rows, &buttons);
}

fn render_checklist(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    dialog_state: &DiskCleanupDialog,
    rows: &[Row<'_>],
    buttons: &[Button<'_>],
) {
    let title = "Disk Cleanup";
    let Some(placement) = dialog::place(f.area(), title, rows, buttons, tracker.offset) else {
        tracker.clear();
        return;
    };
    let selected = match dialog_state.field {
        CleanupField::Item(index) => Some(index),
        CleanupField::Run | CleanupField::Cancel => None,
    };
    let viewport = visible_window(
        dialog_state.candidates.len(),
        usize::from(placement.body.height.saturating_sub(2)),
        tracker.first_body_row,
        selected,
    );
    let visible = rows.get(viewport.start..).unwrap_or_default();
    dialog::render_tracked_at(
        f,
        tracker,
        title,
        Ground::Prompt,
        visible,
        buttons,
        placement,
    );
    tracker.first_body_row = viewport.start;
}

/// A row names what it cleans, where it looks, and how much it holds.
fn row_text(candidate: &CleanupCandidate) -> String {
    let size = match candidate.state {
        CandidateState::Present {
            size: Some(size), ..
        } => size.to_string(),
        CandidateState::Present { size: None, .. } => "measuring\u{2026}".to_owned(),
        CandidateState::Absent => "not found".to_owned(),
    };
    let scanned = scanned_location(candidate);
    let shown = if matches!(candidate.kind, CleanupKind::TaggedCache(_)) {
        scanned.file_name().map_or(scanned.as_path(), Path::new)
    } else {
        &scanned
    };
    // The checkbox renderer treats the first ampersand as a mnemonic marker.
    let location = crate::path_display::label(shown).replacen('&', "&&", 1);
    format!("{} ({location})  [{size}]", candidate.label)
}

/// The folder, or the pattern under it, that a row scans.
pub(super) fn scanned_location(candidate: &CleanupCandidate) -> PathBuf {
    match candidate.kind {
        CleanupKind::HeapDumps => candidate.path.join("*.hprof"),
        CleanupKind::Logs => candidate.path.join("ffm_actions.log, ffm_errors.log"),
        CleanupKind::Temp(scope) => candidate.path.join(scope.pattern()),
        CleanupKind::Path
        | CleanupKind::Contents
        | CleanupKind::SharedTemp
        | CleanupKind::BuildCache { .. }
        | CleanupKind::TaggedCache(_) => candidate.path.clone(),
    }
}

#[cfg(test)]
mod tests;
