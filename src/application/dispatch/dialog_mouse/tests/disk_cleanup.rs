//! Purpose: Exercise a scrolled cleanup checklist through rendered controls.

use super::*;
use crate::models::CleanupField;
use crate::test_support::{buffer_text, disk_cleanup};

const LABELS: [&str; 7] = [
    "First cache",
    "Cache two",
    "Cache three",
    "Cache four",
    "Cache five",
    "Cache six",
    "Last cache",
];

#[test]
fn compact_cleanup_dialog_scrolls_to_the_focused_row_and_clicks_the_visible_candidate() {
    let temp = TempDir::new().expect("temp");
    let rows = LABELS
        .iter()
        .map(|label| disk_cleanup::candidate(label, temp.path()))
        .collect();
    let mut app = disk_cleanup::app(temp.path(), rows);
    let mut terminal = Terminal::new(WritableTestBackend::new(100, 10)).expect("terminal");
    draw(&mut app, &mut terminal);
    let text = buffer_text(&terminal);
    assert!(text.contains("First cache"));
    assert!(!text.contains("Last cache"));

    move_across_rows(&mut app, &mut terminal, KeyCode::Down);
    let text = buffer_text(&terminal);
    assert!(text.contains("Last cache"), "focused row is hidden: {text}");
    assert!(!text.contains("First cache"));
    assert!(text.contains("Clean up"));
    click_text(&mut terminal, &mut app, "Last cache");
    assert_last_candidate_toggled(&app);

    move_across_rows(&mut app, &mut terminal, KeyCode::Up);
    assert!(buffer_text(&terminal).contains("First cache"));
    click_text(&mut terminal, &mut app, "Cancel");
    assert!(matches!(app.overlay, Overlay::None));
}

fn assert_last_candidate_toggled(app: &App) {
    let Overlay::DiskCleanup(dialog) = &app.overlay else {
        panic!("expected the cleanup checklist to remain open");
    };
    assert_eq!(dialog.field, CleanupField::Item(LABELS.len() - 1));
    assert!(!dialog.candidates.last().expect("last row").is_checked());
    assert!(dialog.candidates[0].is_checked());
}

fn move_across_rows(app: &mut App, terminal: &mut Terminal<WritableTestBackend>, code: KeyCode) {
    for _ in 1..LABELS.len() {
        assert!(popup::process_popup_input(
            app,
            KeyEvent::new(code, KeyModifiers::NONE),
        ));
        draw(app, terminal);
    }
}
