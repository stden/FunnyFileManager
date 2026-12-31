//! Purpose: Detail-screen rendering for one selected Windows app and its FOSS matches.

use ratatui::Frame;

use super::super::dialog::{self, Button, Ground, Row};
use super::super::overlays::clip_cells as clip;
use crate::models::win_foss::{AppStatus, FossMatch, InstalledApp, WinFossDialog};
use crate::mouse::DialogMouse;

pub(super) fn render_detail(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    dialog_state: &WinFossDialog,
    max_w: usize,
) {
    let Some(app) = dialog_state.selected_app() else {
        return;
    };
    let lines = detail_lines(app, max_w);
    let rows: Vec<Row<'_>> = lines
        .iter()
        .map(|line| Row::Plain(line))
        .chain(std::iter::once(Row::Divider))
        .collect();
    let install_buttons = [
        Button::new("&Install (winget)").default_button(),
        Button::new("&Back"),
    ];
    let back_only = [Button::new("&Back").default_button()];
    let buttons: &[Button<'_>] = if dialog_state.selected_install_target().is_some() {
        &install_buttons
    } else {
        &back_only
    };
    dialog::render_tracked(
        f,
        tracker,
        app.name.as_str(),
        Ground::Prompt,
        &rows,
        buttons,
    );
}

fn detail_lines(app: &InstalledApp, max_w: usize) -> Vec<String> {
    let ver = app.version.as_deref().unwrap_or("-");
    let pub_name = app.publisher.as_deref().unwrap_or("-");
    let mut lines = vec![
        clip(
            &format!("Application: {} ({}, {ver})", app.name, app.source.label()),
            max_w,
        ),
        clip(&format!("Publisher:   {pub_name}"), max_w),
    ];
    append_status_details(&mut lines, app.status, max_w);
    lines
}

fn append_status_details(lines: &mut Vec<String>, status: AppStatus, max_w: usize) {
    match status {
        AppStatus::Replaceable(matched) => append_replaceable(lines, matched, max_w),
        AppStatus::AlreadyOpenSource { category, license } => {
            lines.push(clip(
                &format!(
                    "Status: Already OpenSource ({license}) — {}",
                    category.label()
                ),
                max_w,
            ));
        }
        AppStatus::Other => {
            lines.push(clip(
                "Status: Runtime / driver / specialized component without a mapped FOSS replacement",
                max_w,
            ));
        }
    }
}

fn append_replaceable(lines: &mut Vec<String>, matched: FossMatch, max_w: usize) {
    lines.push(clip(
        &format!(
            "Primary FOSS ({}): {} ({}) — {}",
            matched.category.label(),
            matched.primary.name,
            matched.primary.license,
            matched.primary.note
        ),
        max_w,
    ));
    let cmd = matched.primary.winget_id.map_or_else(
        || format!("Install: manual / web install ({})", matched.primary.name),
        |id| format!("Command: {}", id.install_command()),
    );
    lines.push(clip(&cmd, max_w));
    if let Some(alt2) = matched.secondary {
        lines.push(clip(
            &format!(
                "Alternative: {} ({}) — {}",
                alt2.name, alt2.license, alt2.note
            ),
            max_w,
        ));
    }
}
