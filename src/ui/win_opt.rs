//! Purpose: Renders the Windows Optimizations checklist and confirmation modal.

use ratatui::Frame;

use super::dialog::{self, Button, Ground, Row};
use crate::models::win_opt::{
    OptimizationRow, WinOptAction, WinOptDialog, WinOptField, WinOptMode,
};
use crate::models::Confirm;

/// Draws the active Windows Optimizations screen (checklist or confirmation).
pub(super) fn render(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog_state: &WinOptDialog,
) {
    match dialog_state.mode {
        WinOptMode::Checklist => render_checklist(f, tracker, dialog_state),
        WinOptMode::Confirm { action, answer } => {
            render_confirm(f, tracker, dialog_state, action, answer);
        }
    }
}

fn render_checklist(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog_state: &WinOptDialog,
) {
    let labels: Vec<String> = dialog_state.rows.iter().copied().map(row_label).collect();
    let rows = checklist_rows(dialog_state, &labels);
    let buttons = checklist_buttons(dialog_state.field);
    dialog::render_tracked(
        f,
        tracker,
        "Windows Optimizations",
        Ground::Prompt,
        &rows,
        &buttons,
    );
}

fn checklist_rows<'a>(dialog_state: &WinOptDialog, labels: &'a [String]) -> Vec<Row<'a>> {
    let privilege = if dialog_state.elevated {
        "Session: Administrator — all tweaks available"
    } else {
        "Session: Standard user — [Admin] tweaks need elevation"
    };
    let mut rows = vec![
        Row::Plain("Performance & Power  (Space: toggle, F5: refresh)"),
        Row::Plain(privilege),
        Row::Divider,
    ];
    for (index, (label, item)) in labels.iter().zip(&dialog_state.rows).enumerate() {
        rows.push(Row::Checkbox {
            label: label.as_str(),
            checked: item.checked,
            focused: dialog_state.field == WinOptField::Item(index),
            enabled: true,
        });
    }
    rows.push(Row::Divider);
    rows
}

fn checklist_buttons(field: WinOptField) -> [Button<'static>; 4] {
    [
        Button::new("&Safe preset").focused(field == WinOptField::SafePreset),
        Button::new("&Apply")
            .default_button()
            .focused(field == WinOptField::Apply),
        Button::new("&Revert").focused(field == WinOptField::Revert),
        Button::new("&Cancel").focused(field == WinOptField::Cancel),
    ]
}

fn render_confirm(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog_state: &WinOptDialog,
    action: WinOptAction,
    answer: Confirm,
) {
    let (title, prompt) = match action {
        WinOptAction::Apply => (
            "Apply Windows Optimizations",
            "Apply the selected Windows optimizations?",
        ),
        WinOptAction::Revert => (
            "Revert Windows Optimizations",
            "Reset the selected items to preset values?",
        ),
    };
    let checked = dialog_state.checked_ids();
    let mut lines = vec![prompt.to_owned()];
    if action == WinOptAction::Revert {
        lines.push("Preset values replace any custom settings.".to_owned());
    }
    dialog::preview_lines(&checked, |id| id.title().to_owned(), &mut lines);
    if !dialog_state.elevated && dialog_state.has_checked_admin() {
        lines.push("Note: [Admin] items require Administrator rights.".to_owned());
    }

    let buttons = [
        Button::new("&Yes").focused(answer.is_yes()),
        Button::new("&No")
            .default_button()
            .focused(!answer.is_yes()),
    ];
    let rows: Vec<Row<'_>> = lines.iter().map(|line| Row::Text(line)).collect();
    dialog::render_tracked(f, tracker, title, Ground::Warning, &rows, &buttons);
}

fn row_label(row: OptimizationRow) -> String {
    let admin = if row.id.requires_admin() {
        " [Admin]"
    } else {
        ""
    };
    format!("{}{admin}  [{}]", row.id.title(), row.status.label())
}

#[cfg(test)]
mod tests;
