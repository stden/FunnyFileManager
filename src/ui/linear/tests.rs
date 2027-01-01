//! Check the Linear dialog against an in-memory terminal.

use super::render;
use crate::lineedit::LineEditor;
use crate::models::services::linear::{Dialog, Field, Issue, Mode};
use crate::mouse::DialogMouse;
use crate::test_support::{buffer_text, WritableTestBackend};
use ratatui::Terminal;

mod interaction;
mod scrolling;

fn issue(index: usize) -> Issue {
    Issue {
        id: format!("internal-{index}"),
        identifier: format!("DEMO-{index}"),
        title: "Check A & B".to_owned(),
        description: "First line\nSecond line\nThird line".to_owned(),
        state: "Open".to_owned(),
        assignee: String::new(),
    }
}

fn draw(dialog: &mut Dialog, size: (u16, u16)) -> (Terminal<WritableTestBackend>, DialogMouse) {
    let mut terminal = Terminal::new(WritableTestBackend::new(size.0, size.1)).unwrap();
    let mut tracker = DialogMouse::default();
    terminal
        .draw(|frame| render(frame, &mut tracker, dialog))
        .unwrap();
    (terminal, tracker)
}

fn screen(dialog: &mut Dialog) -> String {
    buffer_text(&draw(dialog, (80, 24)).0)
}

#[test]
fn connection_shows_both_key_sources_and_keeps_credentials_off_screen() {
    let mut dialog = Dialog::default();
    let setup = screen(&mut dialog);
    for hint in [
        "Linear",
        "F8",
        "clear the clipboard",
        "LINEAR_API_KEY",
        "command line",
        "Esc",
    ] {
        assert!(setup.contains(hint), "{setup}");
    }
    assert!(!setup.contains("Ctrl+V"));
    dialog.connect("lin_api_fake".into());
    let busy = screen(&mut dialog);
    assert!(busy.contains("Loading"), "{busy}");
    assert!(!busy.contains("lin_api_fake"));
}

#[test]
fn list_windows_around_selection_and_only_advertises_available_pages() {
    let mut dialog = Dialog::default();
    dialog.mode = Mode::List;
    dialog.issues = (1..=40).map(issue).collect();
    dialog.selected = 39;
    let list = screen(&mut dialog);
    for hint in [
        "> DEMO-40",
        "Check A & B",
        "Page 1",
        "F3",
        "F4",
        "F5",
        "Esc",
    ] {
        assert!(list.contains(hint), "{list}");
    }
    for hidden in ["DEMO-1", "internal-", "F6", "F7"] {
        assert!(!list.contains(hidden), "{list}");
    }
    dialog.page = 1;
    dialog.next = Some("private-cursor".to_owned());
    let paged = screen(&mut dialog);
    assert!(paged.contains("Page 2") && paged.contains("F6") && paged.contains("F7"));
    assert!(!paged.contains("private-cursor"));
}

#[test]
fn empty_and_failed_lists_offer_different_next_steps() {
    let mut dialog = Dialog::default();
    dialog.mode = Mode::List;
    assert!(screen(&mut dialog).contains("No issues"));
    dialog.error = Some("Access denied".to_owned());
    let failed = screen(&mut dialog);
    assert!(failed.contains("Access denied") && failed.contains("F8"));
}

#[test]
fn detail_keeps_metadata_visible_when_scrolling_the_description() {
    let mut dialog = Dialog::default();
    dialog.mode = Mode::Detail { scroll: 1 };
    dialog.issues.push(issue(7));
    let detail = screen(&mut dialog);
    for text in [
        "DEMO-7",
        "Open",
        "Check A & B",
        "Unassigned",
        "Second line",
        "Third line",
        "F4",
    ] {
        assert!(detail.contains(text), "{detail}");
    }
    assert!(!detail.contains("First line"));
    let selected = dialog.issues.first_mut().unwrap();
    selected.assignee = "Demo team".into();
    selected.description.clear();
    let empty = screen(&mut dialog);
    assert!(empty.contains("Demo team") && empty.contains("No description"));
}

#[test]
fn description_editor_shows_line_breaks_and_places_the_caret_in_cells() {
    let mut dialog = Dialog::default();
    let mut description = LineEditor::default();
    description.set_split("界\n", "tail");
    dialog.mode = Mode::Edit {
        title: LineEditor::new("Fix tests"),
        description,
        field: Field::Description,
    };
    let (mut terminal, tracker) = draw(&mut dialog, (90, 24));
    let text = buffer_text(&terminal);
    for hint in ["Fix tests", "↵tail", "Enter", "F2", "Tab", "Esc"] {
        assert!(text.contains(hint), "{text}");
    }
    let caret = terminal.get_cursor_position().unwrap();
    assert_eq!(caret.x, tracker.body.unwrap().x + 3);
    let Mode::Edit {
        field, description, ..
    } = &mut dialog.mode
    else {
        panic!("editor")
    };
    assert_eq!(description.text(), "界\ntail");
    *field = Field::Title;
    let title_caret = draw(&mut dialog, (90, 24)).0.get_cursor_position().unwrap();
    assert!(title_caret.y < caret.y);
}

#[test]
fn small_terminals_and_missing_selections_are_safe() {
    let mut dialog = Dialog::default();
    dialog.mode = Mode::Detail { scroll: usize::MAX };
    assert!(screen(&mut dialog).contains("No issue"));
    assert!(draw(&mut dialog, (3, 2)).1.area.is_none());
}

#[test]
fn descriptions_wrap_and_never_emit_terminal_controls() {
    let mut dialog = Dialog::default();
    let mut sample = issue(1);
    sample.description = format!("{}end\u{1b}!", "x".repeat(72));
    dialog.issues.push(sample);
    dialog.mode = Mode::Detail { scroll: 0 };
    let text = screen(&mut dialog);
    assert!(text.contains("end�!"), "{text}");
    assert!(!text.contains('\u{1b}'));
}

#[test]
fn pending_changes_show_save_progress_instead_of_keyboard_commands() {
    let mut dialog = Dialog::default();
    dialog.issues.push(issue(2));
    dialog.edit();
    if let Mode::Edit { title, .. } = &mut dialog.mode {
        title.insert_char('!');
    }
    dialog.save();
    let text = screen(&mut dialog);
    assert!(text.contains("Saving issue"), "{text}");
    assert!(!text.contains("F2 Save"));
}
