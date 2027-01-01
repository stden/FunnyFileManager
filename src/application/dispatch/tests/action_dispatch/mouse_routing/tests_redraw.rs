//! Check which mouse gestures actually need another terminal frame.

use super::*;
use crate::application::{event::handle_event, Redraw};
use crate::mouse::{PanelClicks, PanelRowClick};
use MouseButton::{Left, Right};
use MouseEventKind::{Down, Drag, Moved, ScrollDown, ScrollLeft, ScrollUp, Up};

#[test]
fn inert_panel_gestures_skip_redraw() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&["a.txt"]);
    let now = std::time::Instant::now();
    for (kind, row, next) in [
        (Up(Left), 4, PanelRowClick::Activate),
        (Up(Right), 4, PanelRowClick::Select),
        (Down(Right), 4, PanelRowClick::Select),
        (Drag(Left), 4, PanelRowClick::Select),
        (Moved, 4, PanelRowClick::Select),
        (ScrollLeft, 4, PanelRowClick::Select),
        (ScrollDown, 0, PanelRowClick::Select),
        (Down(Left), 99, PanelRowClick::Select),
    ] {
        let mut clicks = PanelClicks::default();
        assert_eq!(clicks.press(PanelSide::Left, 0, now), PanelRowClick::Select);
        let event = Event::Mouse(mouse_at(kind, 10, row));
        let redraw = handle_event(&mut terminal, &mut app, event, &mut clicks).expect("mouse");
        assert_eq!(redraw, Redraw::Unchanged, "{kind:?}");
        assert_eq!(clicks.press(PanelSide::Left, 0, now), next, "{kind:?}");
    }
}

#[test]
fn a_press_release_pair_paints_once_and_still_allows_double_clicks() {
    let (mut app, mut terminal, dir) = app_and_terminal(&[]);
    fs::create_dir(dir.path().join("child")).expect("test setup");
    app.left_panel.load_entries().expect("reload");
    let mut clicks = PanelClicks::default();
    for (kind, expected) in [
        (Down(Left), Redraw::Needed),
        (Up(Left), Redraw::Unchanged),
        (Down(Left), Redraw::Needed),
    ] {
        let event = Event::Mouse(mouse_at(kind, 10, 4));
        let redraw = handle_event(&mut terminal, &mut app, event, &mut clicks).expect("mouse");
        assert_eq!(redraw, expected, "{kind:?}");
    }
    assert!(app.left_panel.path.ends_with("child"));
}

#[test]
fn a_dialog_drag_paints_while_moving_and_releases_without_painting() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&[]);
    app.set_overlay(Overlay::QuitConfirm(models::Confirm::No));
    app.dialog_mouse.grabbed = Some((7, 2));
    let mut clicks = PanelClicks::default();
    for (kind, expected) in [
        (Drag(Left), Redraw::Needed),
        (Up(Left), Redraw::Unchanged),
        (Drag(Left), Redraw::Unchanged),
    ] {
        let event = Event::Mouse(mouse_at(kind, 10, 4));
        let redraw = handle_event(&mut terminal, &mut app, event, &mut clicks).expect("mouse");
        assert_eq!(redraw, expected, "{kind:?}");
    }
    assert_eq!(app.dialog_mouse.offset, (3, 2));
    assert!(app.dialog_mouse.grabbed.is_none());
}

fn single_event(
    terminal: &mut Terminal<WritableTestBackend>,
    app: &mut App,
    mouse: MouseEvent,
) -> Redraw {
    handle_event(
        terminal,
        app,
        Event::Mouse(mouse),
        &mut PanelClicks::default(),
    )
    .expect("mouse")
}

#[test]
fn wheel_on_header_and_rows_moves_the_target_panel_cursor_and_repaints() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&["a.txt", "b.txt"]);
    app.right_panel.select(Some(0));
    let left = app.left_panel.selected();
    for (kind, row, selected) in [(ScrollDown, 2, 1), (ScrollUp, 4, 0)] {
        app.active_panel = PanelSide::Left;
        let redraw = single_event(&mut terminal, &mut app, mouse_at(kind, 60, row));
        assert_eq!(redraw, Redraw::Needed);
        assert_eq!(app.active_panel, PanelSide::Right);
        assert_eq!(app.right_panel.selected(), Some(selected));
        assert_eq!(app.left_panel.selected(), left);
    }
}

#[test]
fn clicking_a_header_repaints_focus_without_moving_the_cursor() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&["a.txt"]);
    app.right_panel.select(Some(1));
    let redraw = single_event(&mut terminal, &mut app, mouse_at(Down(Left), 60, 2));
    assert_eq!(redraw, Redraw::Needed);
    assert_eq!(app.active_panel, PanelSide::Right);
    assert_eq!(app.right_panel.selected(), Some(1));
}

#[test]
fn function_key_press_repaints_help_but_releasing_it_does_not() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&[]);
    let open = single_event(&mut terminal, &mut app, mouse_at(Down(Left), 0, 23));
    assert_eq!(open, Redraw::Needed);
    assert!(matches!(app.overlay, Overlay::Help));
    let release = single_event(&mut terminal, &mut app, mouse_at(Up(Left), 0, 23));
    assert_eq!(release, Redraw::Unchanged);
    assert!(matches!(app.overlay, Overlay::Help));
}

#[test]
fn menu_opens_on_press_and_release_does_not_close_or_repaint_it() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&[]);
    let area = terminal.get_frame().area();
    let column = (0..area.width)
        .find(|&x| crate::ui::heading_at(area, x) == Some(menu::Heading::Files))
        .expect("Files heading");
    let mut clicks = PanelClicks::default();
    for (kind, expected) in [(Down(Left), Redraw::Needed), (Up(Left), Redraw::Unchanged)] {
        let event = Event::Mouse(mouse_at(kind, column, 0));
        let redraw = handle_event(&mut terminal, &mut app, event, &mut clicks).expect("mouse");
        assert_eq!(redraw, expected);
        assert!(matches!(&app.overlay, Overlay::Menu(m) if m.heading == menu::Heading::Files));
    }
}

#[test]
fn wheel_repaints_the_dialog_without_stealing_panel_focus() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&["a.txt"]);
    app.set_overlay(Overlay::NamePrompt(models::NamePrompt::make_folder()));
    let right = app.right_panel.selected();
    let redraw = single_event(&mut terminal, &mut app, mouse_at(ScrollDown, 60, 4));
    assert_eq!(redraw, Redraw::Needed);
    assert_eq!(app.active_panel, PanelSide::Left);
    assert_eq!(app.right_panel.selected(), right);
    assert!(matches!(
        &app.overlay,
        Overlay::NamePrompt(prompt) if prompt.field() != models::NameField::Name
    ));
}

#[test]
fn a_press_on_a_panel_returns_from_the_command_line_and_repaints() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&["a.txt"]);
    let open = single_event(&mut terminal, &mut app, mouse_at(Down(Left), 10, 22));
    assert_eq!(open, Redraw::Needed);
    assert!(matches!(app.overlay, Overlay::CommandLine(_)));
    let focus = single_event(&mut terminal, &mut app, mouse_at(Down(Left), 60, 4));
    assert_eq!(focus, Redraw::Needed);
    assert_eq!(app.active_panel, PanelSide::Right);
    assert_eq!(app.right_panel.selected(), Some(1));
    assert!(!app.overlay.is_active());
}

#[test]
fn console_ignores_panel_clicks_but_repaints_for_the_wheel() {
    let (mut app, mut terminal, _dir) = app_and_terminal(&[]);
    app.view = ViewMode::Console;
    for line in 0..100 {
        app.console.record_output(&format!("line {line}"));
    }
    let before = newest(&app);
    let ignored = single_event(&mut terminal, &mut app, mouse_at(Down(Left), 60, 4));
    assert_eq!(ignored, Redraw::Unchanged);
    assert_eq!(newest(&app), before);
    let scroll = single_event(&mut terminal, &mut app, mouse_at(ScrollUp, 60, 4));
    assert_eq!(scroll, Redraw::Needed);
    assert_ne!(newest(&app), before);
    assert_eq!(app.active_panel, PanelSide::Left);
}
