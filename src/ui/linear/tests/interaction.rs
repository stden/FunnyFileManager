//! Linear interaction details with the regular modal renderer.

use super::*;
use crate::models::{App, Overlay, Panel};
use crate::ui::{overlays::render_overlays, palette};

#[test]
fn first_and_final_pages_show_only_the_available_page_command() {
    let panel = Panel::from_entries(".".into(), Vec::new());
    let mut app = App::with_panels(panel.clone(), panel);
    let mut terminal = Terminal::new(WritableTestBackend::new(80, 24)).unwrap();
    for (page, next, shown, hidden) in [
        (
            0,
            Some("cursor".to_owned()),
            "F6 Next page",
            "F7 Previous page",
        ),
        (1, None, "F7 Previous page", "F6 Next page"),
    ] {
        let mut dialog = Dialog::default();
        dialog.mode = Mode::List;
        dialog.issues.push(issue(3));
        dialog.page = page;
        dialog.next = next;
        app.set_overlay(Overlay::Linear(Box::new(dialog)));
        terminal
            .draw(|frame| render_overlays(frame, &mut app))
            .unwrap();
        let text = buffer_text(&terminal);
        assert!(text.contains("DEMO-3") && text.contains(shown), "{text}");
        assert!(!text.contains(hidden), "{text}");
        assert!(app.dialog_mouse.area.is_some());
    }
}

#[test]
fn selecting_a_line_break_highlights_only_its_display_marker() {
    let mut dialog = Dialog::default();
    let mut description = LineEditor::default();
    description.set_split("a\n", "b");
    description.extend(LineEditor::left);
    dialog.mode = Mode::Edit {
        title: LineEditor::new("Check selection"),
        description,
        field: Field::Description,
    };
    let (mut terminal, tracker) = draw(&mut dialog, (80, 24));
    let caret = terminal.get_cursor_position().unwrap();
    assert_eq!(caret.x, tracker.body.unwrap().x + 1);
    let buffer = terminal.backend().buffer();
    let marker = &buffer[(caret.x, caret.y)];
    assert_eq!(marker.symbol(), "↵");
    assert_eq!(marker.bg, palette::FIELD_SELECTED_BG);
    assert_ne!(
        buffer[(caret.x + 1, caret.y)].bg,
        palette::FIELD_SELECTED_BG
    );
}
