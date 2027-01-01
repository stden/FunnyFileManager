//! Themes and `NO_COLOR` over the screens the interface draws.

use ratatui::{
    backend::TestBackend,
    buffer::{Buffer, Cell},
    style::Color,
    Terminal,
};

use crate::{
    config::themes::{builtin, builtin_names, Palette, Slot, BASE},
    models::{App, FileName},
    ui::palette,
};

use super::{fixtures, render};

mod mapping;
mod monochrome;

const WIDTH: u16 = 80;
const HEIGHT: u16 = 24;

fn case(name: &str) -> fixtures::Case {
    fixtures::cases()
        .into_iter()
        .find(|case| case.name == name)
        .unwrap()
}

fn draw(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).unwrap();
    terminal.draw(|frame| crate::ui::ui(frame, app)).unwrap();
    terminal.backend().buffer().clone()
}

/// The first cell of `text` on the screen.
fn cell<'a>(buffer: &'a Buffer, text: &str) -> &'a Cell {
    let symbols: Vec<&str> = buffer.content.iter().map(Cell::symbol).collect();
    let wanted: Vec<String> = text.chars().map(String::from).collect();
    let start = symbols
        .windows(wanted.len())
        .position(|window| window.iter().zip(&wanted).all(|(cell, ch)| cell == ch))
        .unwrap_or_else(|| panic!("{text:?} is not drawn"));
    &buffer.content[start]
}

fn colours(cell: &Cell) -> (Color, Color) {
    (cell.fg, cell.bg)
}

/// Two files and a folder; the cursor on `aaa`, `bbb` marked.
fn listing() -> App {
    let mut app = case("panels").app;
    let entries = ["aaa", "bbb"].map(|name| crate::models::DirEntry {
        name: name.to_owned(),
        ..crate::models::DirEntry::default()
    });
    app.left_panel = crate::models::Panel::from_entries("/left".into(), entries.to_vec());
    app.left_panel.select(Some(0));
    app.left_panel.marked.insert(FileName::from("bbb"));
    app
}

fn pair(theme: &Palette, text: Slot, ground: Slot) -> (Color, Color) {
    (theme.get(text), theme.get(ground))
}

#[test]
fn a_theme_colours_the_cursor_a_marked_file_and_the_key_bar() {
    let mut app = listing();
    app.settings.set_theme("norton-commander");
    let theme = builtin("norton-commander").unwrap();
    let screen = draw(&mut app);
    assert_eq!(
        colours(cell(&screen, "aaa")),
        pair(&theme, Slot::CursorFg, Slot::CursorBg)
    );
    assert_eq!(
        colours(cell(&screen, "bbb")),
        pair(&theme, Slot::PanelMarked, Slot::PanelBg)
    );
    assert_eq!(
        colours(cell(&screen, "Help")),
        pair(&theme, Slot::KeybarFg, Slot::KeybarBg)
    );
    assert_eq!(
        colours(cell(&screen, "1Help")),
        pair(&theme, Slot::KeybarNumberFg, Slot::KeybarNumberBg)
    );
}

#[test]
fn the_far_table_matches_the_colours_the_interface_draws() {
    for highlighting in ["on", "off"] {
        let mut plain = case("panels");
        let expected = render(&mut plain, "blue", highlighting, WIDTH, HEIGHT);
        let mut themed = case("panels");
        themed.app.settings.set_theme(BASE);
        let found = render(&mut themed, "blue", highlighting, WIDTH, HEIGHT);
        // Named colours have no counterpart in a table of RGB values.
        for (index, (found, expected)) in found.content.iter().zip(&expected.content).enumerate() {
            if matches!(expected.fg, Color::Rgb(..)) {
                assert_eq!(found, expected, "highlighting {highlighting}, cell {index}");
            }
        }
    }
}

#[test]
fn every_built_in_theme_keeps_every_screen_legible() {
    for name in builtin_names() {
        for mut case in fixtures::cases() {
            case.app.settings.set_theme(name);
            let screen = render(&mut case, "blue", "on", WIDTH, HEIGHT);
            for (index, cell) in screen.content.iter().enumerate() {
                let text = cell.symbol().chars().any(char::is_alphanumeric);
                let (x, y) = screen.pos_of(index);
                assert!(
                    !text || cell.fg != cell.bg || cell.fg == Color::Reset,
                    "{name} {}: {:?} at {x},{y} is {:?} on itself",
                    case.name,
                    cell.symbol(),
                    cell.fg
                );
                assert_ne!(
                    cell.bg,
                    palette::BACKGROUND,
                    "{name} {}: {x},{y} kept Far's ground",
                    case.name
                );
            }
        }
    }
}

#[test]
fn a_dialog_and_its_shadow_take_the_theme() {
    let mut app = listing();
    app.settings.set_theme("light");
    let theme = builtin("light").unwrap();
    app.set_overlay(crate::models::Overlay::QuitConfirm(
        crate::models::Confirm::default(),
    ));
    let screen = draw(&mut app);
    for slot in [Slot::DialogBg, Slot::ButtonBg, Slot::ShadowBg] {
        assert!(
            screen.content.iter().any(|cell| cell.bg == theme.get(slot)),
            "{}",
            slot.name()
        );
    }
}
