//! Purpose: Cleanup checklist text, disabled rows, and keyboard focus rendering.

use ratatui::{buffer::Buffer, Terminal};
use tempfile::TempDir;

use crate::models::{
    App, CandidateState, CleanupCandidate, CleanupField, CleanupKind, DiskCleanupDialog, FileSize,
    Overlay, TempScope,
};
use crate::test_support::disk_cleanup::{app, candidate};
use crate::test_support::{buffer_text, WritableTestBackend};
use crate::ui::{palette, Cells};

fn draw(app: &mut App) -> Terminal<WritableTestBackend> {
    let mut terminal = Terminal::new(WritableTestBackend::new(100, 24)).unwrap();
    terminal.draw(|frame| crate::ui::ui(frame, app)).unwrap();
    terminal
}

fn locate(buffer: &Buffer, label: &str) -> (u16, u16) {
    for y in 0..buffer.area.height {
        let text: String = (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect();
        if let Some((before, _)) = text.split_once(label) {
            return (u16::try_from(Cells::of(before).get()).unwrap(), y);
        }
    }
    panic!("missing {label}");
}

#[test]
fn checklist_shows_sizes_pending_measurement_and_dimmed_missing_rows() {
    let temp = TempDir::new().unwrap();
    let mut app = mixed_checklist(temp.path());
    let terminal = draw(&mut app);
    let text = buffer_text(&terminal);
    let path = temp.path().display();
    for label in [
        "Disk Cleanup".to_owned(),
        format!("[x] Selected ({path})  [7 B]"),
        format!("[ ] Missing ({path})  [not found]"),
        format!("Pending ({path})  [measuring…]"),
        "Clean up".to_owned(),
        "Cancel".to_owned(),
    ] {
        assert!(text.contains(&label), "missing {label}: {text}");
    }
    let buffer = terminal.backend().buffer();
    assert_eq!(
        buffer[locate(buffer, "Selected")].bg,
        palette::DIALOG_FOCUS_BG
    );
    assert!(buffer[locate(buffer, "Missing")]
        .modifier
        .contains(ratatui::style::Modifier::ITALIC));
}

fn mixed_checklist(path: &std::path::Path) -> App {
    let mut selected = candidate("Selected", path);
    selected.state = CandidateState::Present {
        size: Some(FileSize::from_bytes(7)),
        checked: true,
    };
    let mut missing = candidate("Missing", path);
    missing.state = CandidateState::Absent;
    app(path, vec![selected, missing, candidate("Pending", path)])
}

#[test]
fn button_focus_moves_without_highlighting_the_checklist() {
    let temp = TempDir::new().unwrap();
    let mut app = app(temp.path(), vec![candidate("Cache", temp.path())]);
    for (field, label) in [
        (CleanupField::Run, "Clean up"),
        (CleanupField::Cancel, "Cancel"),
    ] {
        let Overlay::DiskCleanup(dialog) = &mut app.overlay else {
            panic!("cleanup")
        };
        dialog.field = field;
        let terminal = draw(&mut app);
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[locate(buffer, label)].bg, palette::DIALOG_FOCUS_BG);
        assert_ne!(buffer[locate(buffer, "Cache")].bg, palette::DIALOG_FOCUS_BG);
    }
}

#[test]
fn a_screen_too_short_for_the_checklist_clears_its_mouse_geometry() {
    let dialog = DiskCleanupDialog::default();
    let mut tracker = crate::mouse::DialogMouse {
        area: Some(ratatui::layout::Rect::new(0, 0, 7, 5)),
        first_body_row: 3,
        ..Default::default()
    };
    let mut terminal = Terminal::new(WritableTestBackend::new(100, 4)).unwrap();
    terminal
        .draw(|frame| super::render(frame, &mut tracker, &dialog))
        .unwrap();
    assert!(tracker.area.is_none());
    assert_eq!(tracker.first_body_row, 0);
}

#[test]
fn project_cleanup_rows_show_the_cache_name_and_profile_pattern() {
    let temp = TempDir::new().unwrap();
    let cache = temp.path().join("project".repeat(15)).join(".build&test");
    std::fs::create_dir_all(&cache).unwrap();
    let mut tagged = CleanupCandidate {
        kind: CleanupKind::TaggedCache(file_id::get_file_id(&cache).unwrap()),
        ..candidate("Tagged project cache", &cache)
    };
    let mut profiles = CleanupCandidate {
        kind: CleanupKind::Temp(TempScope::CoverageProfiles(
            file_id::get_file_id(temp.path()).unwrap(),
        )),
        ..candidate("Coverage profiles", temp.path())
    };
    tagged.toggle_checked();
    profiles.toggle_checked();
    let mut app = app(temp.path(), vec![tagged, profiles]);

    let text = buffer_text(&draw(&mut app));

    assert!(text.contains("[ ] Tagged project cache (.build&test)"));
    assert!(text.contains("*.profraw"));
}

/// Each row names the folder it measures and deletes, so a label can never
/// promise `~/.cache/pip` while the dialog scans somewhere else.
#[test]
fn every_default_row_shows_the_path_it_scans() {
    let temp = TempDir::new().unwrap();
    let rows = DiskCleanupDialog::new().candidates;
    let mut app = app(temp.path(), rows.clone());
    // Allow room for the checkbox and frame even with a long Cargo cache path.
    let width = rows
        .iter()
        .map(|row| Cells::of(&super::row_text(row)).get() + 16)
        .max()
        .unwrap()
        .max(100);
    let mut terminal =
        Terminal::new(WritableTestBackend::new(u16::try_from(width).unwrap(), 60)).unwrap();
    terminal
        .draw(|frame| crate::ui::ui(frame, &mut app))
        .unwrap();
    let text = buffer_text(&terminal);
    for row in &rows {
        let folder = row.path.display().to_string();
        assert!(
            text.contains(&folder),
            "{} does not show {folder}: {text}",
            row.label
        );
    }
}
