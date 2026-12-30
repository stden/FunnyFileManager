//! The arrows and the gallery walk the pictures the active panel lists.

use super::super::process;
use super::*;
use crate::models::Panel;
use crossterm::event::KeyModifiers;

/// Three pictures among other entries, the viewer open on `name`.
fn viewing(name: &str) -> (tempfile::TempDir, App) {
    let dir = tempfile::tempdir().unwrap();
    for file in ["a.png", "b.JPG", "c.gif", "note.txt"] {
        std::fs::write(dir.path().join(file), b"x").unwrap();
    }
    std::fs::create_dir(dir.path().join("folder.png")).unwrap();
    let panel = Panel::new(dir.path().to_path_buf()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    image::show(&mut app, &dir.path().join(name));
    (dir, app)
}

fn press(app: &mut App, codes: &[KeyCode]) {
    for code in codes {
        assert!(process(app, *code, KeyModifiers::NONE));
    }
}

fn shown(app: &App) -> &str {
    let Overlay::Viewer(viewer) = &app.overlay else {
        return "closed";
    };
    viewer.title()
}

fn selected(app: &App) -> &str {
    let entry = app.get_active_panel_ref().get_selected_entry();
    entry.map_or("", |entry| &entry.name)
}

#[test]
fn arrows_and_page_keys_show_the_neighbours_and_stop_at_the_ends() {
    let (_dir, mut app) = viewing("a.png");
    for (code, name) in [
        (KeyCode::Left, "a.png"),
        (KeyCode::Right, "b.JPG"),
        (KeyCode::Down, "c.gif"),
        (KeyCode::PageDown, "c.gif"),
        (KeyCode::Up, "b.JPG"),
        (KeyCode::PageUp, "a.png"),
    ] {
        press(&mut app, &[code]);
        assert_eq!(shown(&app), name, "{code:?}");
        assert_eq!(selected(&app), name, "the panel follows {code:?}");
    }
}

#[test]
fn a_magnified_picture_is_moved_by_the_arrows_and_left_by_the_page_keys() {
    let (_dir, mut app) = viewing("a.png");
    press(&mut app, &[KeyCode::Char('+'), KeyCode::Right]);
    assert_eq!(shown(&app), "a.png");
    press(&mut app, &[KeyCode::PageDown]);
    assert_eq!(shown(&app), "b.JPG");
}

#[test]
fn enter_opens_the_gallery_and_enter_in_it_opens_the_chosen_picture() {
    let (_dir, mut app) = viewing("a.png");
    let moves = [
        KeyCode::Enter,
        KeyCode::End,
        KeyCode::Home,
        KeyCode::Down,
        KeyCode::Up,
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::Right,
        KeyCode::Right,
        KeyCode::Left,
        KeyCode::Char('+'),
    ];
    press(&mut app, &moves);
    assert_eq!(shown(&app), "a.png", "the gallery only chooses");
    press(&mut app, &[KeyCode::Enter]);
    assert_eq!((shown(&app), selected(&app)), ("b.JPG", "b.JPG"));
    assert!(app.get_viewer().unwrap().gallery.is_none());
}

#[test]
fn escape_leaves_the_gallery_and_f3_closes_the_viewer() {
    let (_dir, mut app) = viewing("a.png");
    press(&mut app, &[KeyCode::Enter, KeyCode::Right, KeyCode::Esc]);
    assert_eq!(shown(&app), "a.png");
    assert!(app.get_viewer().unwrap().gallery.is_none());
    press(&mut app, &[KeyCode::Enter, KeyCode::F(3)]);
    assert_eq!(shown(&app), "closed");
}

#[test]
fn a_picture_the_panel_does_not_list_stays_and_enter_closes_it() {
    let (_dir, mut app) = viewing("a.png");
    let elsewhere = tempfile::tempdir().unwrap();
    image::show(&mut app, &elsewhere.path().join("other.png"));
    press(&mut app, &[KeyCode::Right]);
    assert_eq!(shown(&app), "other.png");
    press(&mut app, &[KeyCode::Enter]);
    assert_eq!(shown(&app), "closed");
}

#[test]
fn without_a_picture_viewer_nothing_happens() {
    let (_dir, mut app) = viewing("a.png");
    app.close_overlay();
    image::step(&mut app, true);
    assert!(!image::open_gallery(&mut app));
    assert!(!key(&mut app, KeyCode::Enter));
    assert!(!gallery_key(&mut app, KeyCode::Enter));
}
