//! Purpose: Renders the Windows Performance Bottlenecks checklist and confirmation modal.

use ratatui::Frame;

use super::dialog::{self, Button, Ground, Row};
use crate::models::win_bottlenecks::{
    BottleneckField, BottleneckFinding, BottleneckMode, BottleneckWork, WinBottlenecksDialog,
};
use crate::models::Confirm;

/// Draws the active Windows Performance Bottlenecks modal.
pub(super) fn render(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog_state: &WinBottlenecksDialog,
) {
    match dialog_state.mode {
        BottleneckMode::List => render_list(f, tracker, dialog_state),
        BottleneckMode::Confirm { answer } => render_confirm(f, tracker, dialog_state, answer),
        BottleneckMode::Queued(work) | BottleneckMode::Running(work) => {
            let close = [Button::new("&Close").focused(true)];
            dialog::render_tracked(
                f,
                tracker,
                "Windows Performance Bottlenecks",
                Ground::Prompt,
                &[Row::Text(work.label())],
                if work == BottleneckWork::Apply {
                    &[]
                } else {
                    &close
                },
            );
        }
    }
}

fn render_list(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog_state: &WinBottlenecksDialog,
) {
    let labels: Vec<String> = dialog_state.findings.iter().map(row_label).collect();
    let rows = list_rows(dialog_state, &labels);
    let buttons = list_buttons(dialog_state.field);
    dialog::render_tracked(
        f,
        tracker,
        "Windows Performance Bottlenecks",
        Ground::Prompt,
        &rows,
        &buttons,
    );
}

fn list_rows<'a>(dialog_state: &'a WinBottlenecksDialog, labels: &'a [String]) -> Vec<Row<'a>> {
    let privilege = if dialog_state.elevation.is_admin() {
        "Session: Administrator — all bottleneck fixes available"
    } else {
        "Session: Standard user — [Admin] fixes need elevation"
    };
    let mut rows = vec![
        Row::Text(&dialog_state.summary),
        Row::Plain(privilege),
        Row::Plain("Keys: Space toggle, A select issues, R/F5 rescan"),
        Row::Divider,
    ];
    for (index, (label, item)) in labels.iter().zip(&dialog_state.findings).enumerate() {
        rows.push(Row::Checkbox {
            label: label.as_str(),
            checked: item.checked,
            focused: dialog_state.field == BottleneckField::Item(index),
            enabled: true,
        });
    }
    rows.push(Row::Divider);
    rows
}

fn list_buttons(field: BottleneckField) -> [Button<'static>; 4] {
    [
        Button::new("Select &all issues").focused(field == BottleneckField::SelectIssues),
        Button::new("&Fix selected")
            .default_button()
            .focused(field == BottleneckField::FixSelected),
        Button::new("&Rescan").focused(field == BottleneckField::Rescan),
        Button::new("&Close").focused(field == BottleneckField::Close),
    ]
}

fn render_confirm(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog_state: &WinBottlenecksDialog,
    answer: Confirm,
) {
    let checked = dialog_state.checked_ids();
    let mut lines = vec!["Apply automated fixes for the selected bottlenecks?".to_owned()];
    dialog::preview_lines(&checked, |id| id.title().to_owned(), &mut lines);
    if !dialog_state.elevation.is_admin() && dialog_state.has_checked_admin() {
        lines.push("Note: [Admin] fixes require Administrator rights.".to_owned());
    }
    let buttons = [
        Button::new("&Yes").focused(answer.is_yes()),
        Button::new("&No")
            .default_button()
            .focused(!answer.is_yes()),
    ];
    let rows: Vec<Row<'_>> = lines.iter().map(|line| Row::Text(line)).collect();
    dialog::render_tracked(
        f,
        tracker,
        "Fix Windows Bottlenecks",
        Ground::Warning,
        &rows,
        &buttons,
    );
}

fn row_label(row: &BottleneckFinding) -> String {
    let admin = if row.id.requires_admin() {
        " [Admin]"
    } else {
        ""
    };
    format!(
        "[{}] {}{admin} — {}",
        row.severity.label(),
        row.id.title(),
        row.detail
    )
}

#[cfg(test)]
mod tests;
