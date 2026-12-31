//! Purpose: Renders the Windows open-source alternatives advisor list, detail view, and modal.

mod detail;
#[cfg(test)]
mod tests;

use ratatui::Frame;

use super::dialog::{self, Button, Ground, Row};
use super::overlays::clip_cells as clip;
use crate::models::win_foss::{AppStatus, InstallTarget, InstalledApp, WinFossDialog, WinFossMode};
use crate::models::Confirm;
use crate::mouse::DialogMouse;

const TITLE: &str = "Windows OpenSource Alternatives";

/// Draws whichever screen of the Windows open-source advisor is active.
pub(super) fn render(f: &mut Frame<'_>, tracker: &mut DialogMouse, dialog_state: &WinFossDialog) {
    let max_w = usize::from(f.area().width.saturating_sub(12)).clamp(36, 92);
    match &dialog_state.mode {
        WinFossMode::List => render_list(f, tracker, dialog_state, max_w),
        WinFossMode::Detail => detail::render_detail(f, tracker, dialog_state, max_w),
        WinFossMode::ConfirmInstall { answer, target } => {
            render_confirm(f, tracker, *answer, target, max_w);
        }
    }
}

fn render_list(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    dialog_state: &WinFossDialog,
    max_w: usize,
) {
    let header = clip(&dialog_state.summary, max_w);
    let bar = clip(
        &format!(
            "Filter: {} (Tab) | Enter Details | I Install | E Export | R Rescan",
            dialog_state.filter.label()
        ),
        max_w,
    );
    let items = formatted_rows(dialog_state, max_w);
    let mut rows = vec![Row::Text(&header), Row::Plain(&bar), Row::Divider];
    if items.is_empty() {
        rows.push(Row::Plain("No installed apps match this filter"));
    } else {
        rows.extend(items.iter().map(|line| Row::Plain(line)));
    }
    rows.push(Row::Divider);
    let buttons = [
        Button::new("&Details").default_button(),
        Button::new("&Filter"),
        Button::new("&Install"),
        Button::new("&Export"),
        Button::new("&Close"),
    ];
    dialog::render_tracked(f, tracker, TITLE, Ground::Prompt, &rows, &buttons);
}

fn formatted_rows(dialog_state: &WinFossDialog, max_w: usize) -> Vec<String> {
    let visible = dialog_state.visible_indices();
    let window = dialog_state.visible_window();
    let cursor = dialog_state.cursor.index();
    window
        .filter_map(|vis_idx| {
            let app_idx = *visible.get(vis_idx)?;
            let app = dialog_state.apps.get(app_idx)?;
            let cur = if vis_idx == cursor { ">" } else { " " };
            Some(clip(&format_app_line(cur, app), max_w))
        })
        .collect()
}

fn format_app_line(cur: &str, app: &InstalledApp) -> String {
    let tag = app.status.tag();
    match app.status {
        AppStatus::Replaceable(matched) => {
            format!("{cur} [{tag}] {} -> {}", app.name, matched.primary.name)
        }
        AppStatus::AlreadyOpenSource { license, .. } => {
            format!("{cur} [{tag}] {} ({license})", app.name)
        }
        AppStatus::Other => {
            format!("{cur} [{tag}] {} ({})", app.name, app.source.label())
        }
    }
}

fn confirm_lines(target: &InstallTarget, max_w: usize) -> [String; 3] {
    [
        clip(
            &format!(
                "Install OpenSource alternative {} ({})?",
                target.alternative_name, target.license
            ),
            max_w,
        ),
        clip(&format!("Replaces: {}", target.replaces), max_w),
        clip(
            &format!("Command:  {}", target.winget_id.install_command()),
            max_w,
        ),
    ]
}

fn render_confirm(
    f: &mut Frame<'_>,
    tracker: &mut DialogMouse,
    answer: Confirm,
    target: &InstallTarget,
    max_w: usize,
) {
    let [head, replaces, cmd] = &confirm_lines(target, max_w);
    let rows = [
        Row::Text(head),
        Row::Plain(replaces),
        Row::Plain(cmd),
        Row::Divider,
    ];
    let buttons = [
        Button::new("&Yes").focused(answer.is_yes()),
        Button::new("&No")
            .default_button()
            .focused(!answer.is_yes()),
    ];
    dialog::render_tracked(
        f,
        tracker,
        "Install OpenSource Alternative",
        Ground::Warning,
        &rows,
        &buttons,
    );
}
