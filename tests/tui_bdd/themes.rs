//! Purpose: Theme files, immediate application, and persistence through the live TUI.

use std::fs;

use cucumber::{gherkin::Step, given, then, when};
use ratatui::{layout::Size, style::Color};

use super::{session::Session, settings::settings_file, TuiWorld};

fn parse_hex_rgb(hex: &str) -> Color {
    let digits = hex
        .strip_prefix('#')
        .unwrap_or_else(|| panic!("expected #rrggbb hex color, got {hex:?}"));
    assert_eq!(digits.len(), 6, "expected 6 hex digits in {hex:?}");
    let [_, r, g, b] = u32::from_str_radix(digits, 16)
        .unwrap_or_else(|error| panic!("invalid hex color {hex:?}: {error}"))
        .to_be_bytes();
    Color::Rgb(r, g, b)
}

#[given(expr = "the workspace theme file {string} holds:")]
#[expect(
    clippy::needless_pass_by_ref_mut,
    reason = "Cucumber dictates step signatures: the world arrives as `&mut`"
)]
fn theme_fixture(world: &mut TuiWorld, name: String, step: &Step) {
    let path = world.root().join("config").join("themes").join(name);
    fs::create_dir_all(path.parent().expect("themes dir")).expect("themes dir");
    let body = step.docstring.as_deref().expect("a doc string").trim();
    fs::write(path, format!("{body}\n")).expect("theme fixture");
}

#[when(expr = "I reopen the TUI on the workspace settings at {int} by {int}")]
fn reopen_with_settings(world: &mut TuiWorld, width: u16, height: u16) {
    world.finish();
    world.session = Some(Session::with_settings(
        world.path("left", ""),
        world.path("right", ""),
        settings_file(world, "settings.yaml"),
        Size::new(width, height),
    ));
}

#[then(expr = "the screen uses background color {string}")]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Cucumber dictates step signatures: captured args arrive owned"
)]
fn uses_background(world: &mut TuiWorld, hex: String) {
    let color = parse_hex_rgb(&hex);
    assert!(
        world.ui().contains_bg(color),
        "expected background color {color:?}\n{}",
        world.ui().text()
    );
}

#[then(expr = "the screen does not use background color {string}")]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Cucumber dictates step signatures: captured args arrive owned"
)]
fn omits_background(world: &mut TuiWorld, hex: String) {
    let color = parse_hex_rgb(&hex);
    assert!(
        !world.ui().contains_bg(color),
        "unexpected background color {color:?}\n{}",
        world.ui().text()
    );
}
