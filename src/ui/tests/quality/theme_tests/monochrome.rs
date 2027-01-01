//! Purpose: What `NO_COLOR` shows with attributes instead of colour.

use ratatui::{
    backend::CrosstermBackend,
    style::{Color, Modifier},
};

use super::{cell, colours, draw, listing};
use crate::{command::language::SettingsPage, config::themes::Display, models::App};

fn without_colour() -> App {
    let mut app = listing();
    app.settings.display = Display {
        no_color: true,
        truecolor: true,
    };
    app
}

#[test]
fn without_colour_the_cursor_and_a_mark_are_shown_by_attributes() {
    let mut app = without_colour();
    let screen = draw(&mut app);
    assert!(screen
        .content
        .iter()
        .all(|cell| colours(cell) == (Color::Reset, Color::Reset)));
    assert!(cell(&screen, "aaa").modifier.contains(Modifier::REVERSED));
    assert!(cell(&screen, "Help").modifier.contains(Modifier::REVERSED));
    let marked = cell(&screen, "bbb").modifier;
    assert!(marked.contains(Modifier::UNDERLINED));
    assert!(!marked.contains(Modifier::REVERSED));
}

#[test]
fn without_colour_no_colour_sequence_cancels_the_attributes() {
    let mut app = without_colour();
    app.settings.set(SettingsPage::Colors, "gray").unwrap();
    let screen = draw(&mut app);
    let mut output = Vec::new();
    let cells = screen.content.iter().enumerate().map(|(index, cell)| {
        let (x, y) = screen.pos_of(index);
        (x, y, cell)
    });
    ratatui::backend::Backend::draw(&mut CrosstermBackend::new(&mut output), cells).unwrap();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("\x1b[7m"), "no reverse video");
    assert!(!output.contains("\x1b[38;"), "a colour was set");
}

#[test]
fn without_colour_a_selected_row_and_an_input_field_stand_out() {
    let mut app = without_colour();
    crate::ops::menu::settings::open(&mut app, SettingsPage::Colors);
    let list = draw(&mut app);
    assert!(cell(&list, "blue").modifier.contains(Modifier::REVERSED));
    assert!(!cell(&list, "gray").modifier.contains(Modifier::REVERSED));

    crate::ops::menu::settings::open(&mut app, SettingsPage::Editor);
    let prompt = draw(&mut app);
    assert!(cell(&prompt, "4 ").modifier.contains(Modifier::UNDERLINED));
}
