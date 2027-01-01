//! Linear connection, issue list, detail and editing dialogs.

use ratatui::Frame;
use std::borrow::Cow;

use super::dialog::{self, Ground, Row};
use super::overlays::{clip_cells, list_window};
use super::printable_name;
use crate::lineedit::LineEditor;
use crate::models::services::linear::{Dialog, Field, Issue, Mode};
use crate::mouse::DialogMouse;

mod description;

pub(super) fn render(frame: &mut Frame<'_>, tracker: &mut DialogMouse, state: &mut Dialog) {
    let width = usize::from(frame.area().width.saturating_sub(8)).clamp(2, 100);
    let height = usize::from(frame.area().height.saturating_sub(12)).clamp(1, 24);
    let (heading, lines) = content(state, width, height);
    let mut rows: Vec<_> = lines.iter().map(|line| Row::Plain(line)).collect();
    let (shown_title, shown_description);
    if let Mode::Edit {
        title,
        description,
        field,
    } = &state.mode
    {
        shown_title = visible(title.text());
        shown_description = visible(description.text());
        let title_active = matches!(field, Field::Title);
        rows.extend([
            Row::Label("Title"),
            input(title, &shown_title, title_active),
            Row::Label("Description"),
            input(description, &shown_description, !title_active),
        ]);
    }
    rows.push(Row::Divider);
    let error = state.error.as_deref().map(printable_name);
    rows.extend(error.as_deref().map(Row::Plain));
    let keys = shortcuts(state);
    rows.extend(keys.iter().map(|line| Row::Plain(line)));
    let caret = dialog::render_tracked(frame, tracker, &heading, Ground::Prompt, &rows, &[]);
    if let Some(position) = caret.filter(|_| !state.is_busy()) {
        frame.set_cursor_position(position);
    }
}

fn content(state: &mut Dialog, width: usize, height: usize) -> (String, Vec<String>) {
    let busy = state.is_busy();
    match &mut state.mode {
        Mode::Connect if busy => ("Linear".to_owned(), Vec::new()),
        Mode::Connect => (
            "Connect to Linear".to_owned(),
            vec![
                "Copy your personal API key, press F8, then clear the clipboard.".to_owned(),
                "Never paste the key into the command line.".to_owned(),
                "You can also set LINEAR_API_KEY before starting FFM.".to_owned(),
            ],
        ),
        Mode::List => (
            format!("Linear issues · Page {}", state.page.saturating_add(1)),
            list(state, width, height),
        ),
        Mode::Detail { scroll } => (
            "Linear issue".to_owned(),
            details(state.issues.get(state.selected), scroll, width, height),
        ),
        Mode::Edit { .. } => ("Edit Linear issue".to_owned(), Vec::new()),
    }
}

fn list(state: &Dialog, width: usize, height: usize) -> Vec<String> {
    if state.issues.is_empty() {
        return if state.is_busy() || state.error.is_some() {
            Vec::new()
        } else {
            vec!["No issues on this page".to_owned()]
        };
    }
    list_window(state.issues.len(), state.selected, height)
        .filter_map(|index| {
            let issue = state.issues.get(index)?;
            let mark = if index == state.selected { '>' } else { ' ' };
            let summary = format!(
                "{mark} {} [{}] {}",
                issue.identifier, issue.state, issue.title
            );
            Some(clip_cells(&printable_name(&summary), width))
        })
        .collect()
}

fn details(
    selected: Option<&Issue>,
    scroll: &mut usize,
    width: usize,
    height: usize,
) -> Vec<String> {
    let Some(issue) = selected else {
        *scroll = 0;
        return vec!["No issue selected".to_owned()];
    };
    let assignee = if issue.assignee.is_empty() {
        "Unassigned"
    } else {
        &issue.assignee
    };
    let summary = format!("{}  {}", issue.identifier, issue.title);
    let metadata = format!("{}  ·  {assignee}", issue.state);
    let mut lines = vec![
        clip_cells(&printable_name(&summary), width),
        clip_cells(&printable_name(&metadata), width),
        String::new(),
    ];
    let body = description::viewport(&issue.description, scroll, width, height);
    if body.is_empty() {
        lines.push("No description".to_owned());
    } else {
        lines.extend(body);
    }
    lines
}

fn shortcuts(state: &Dialog) -> Vec<&'static str> {
    if state.is_busy() {
        return if matches!(state.mode, Mode::Edit { .. }) {
            vec!["Saving issue…"]
        } else {
            vec!["Loading issues…"]
        };
    }
    match state.mode {
        Mode::Connect => vec!["F8 Connect from clipboard  Esc Close"],
        Mode::List => {
            let mut hints = vec!["Enter/F3 Details  F4 Edit  F5 Reload  Esc Disconnect"];
            match (state.page > 0, state.next.is_some()) {
                (true, true) => hints.push("F6 Next page  F7 Previous page"),
                (true, false) => hints.push("F7 Previous page"),
                (false, true) => hints.push("F6 Next page"),
                (false, false) => {}
            }
            if state.error.is_some() {
                hints.push("F8 Reconnect with a new API key");
            }
            hints
        }
        Mode::Detail { .. } => vec!["Up/Down Scroll  F4 Edit  Esc Back"],
        Mode::Edit { .. } => vec!["Tab Switch field  Enter New line  F2 Save  Esc Cancel"],
    }
}

fn visible(text: &str) -> Cow<'_, str> {
    if text.contains('\n') {
        Cow::Owned(printable_name(&text.replace('\n', "↵")).into_owned())
    } else {
        printable_name(text)
    }
}

/// Recompute byte offsets after replacing line breaks and control characters.
fn input<'a>(line: &'a LineEditor, shown: &'a str, focused: bool) -> Row<'a> {
    let edit = Row::line(line, focused, false).edit().map(|mut edit| {
        let offset = |end| visible(line.text().get(..end).unwrap_or_default()).len();
        edit.caret = offset(edit.caret);
        edit.selection = edit.selection.map(|(a, b)| (offset(a), offset(b)));
        edit
    });
    Row::Input {
        value: shown,
        focused,
        history: false,
        edit,
    }
}

#[cfg(test)]
mod tests;
