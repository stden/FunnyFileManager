//! Color themes, 256-color quantization, and `NO_COLOR` monochrome steps.

use cucumber::{given, then, when};
use ratatui::style::{Color, Modifier};
use std::path::Path;

use super::BehaviorWorld;
use crate::{
    menu::SettingsPage,
    models::{MenuDialog, Overlay},
};

fn parse_hex(hex: &str) -> Color {
    let raw = hex.strip_prefix('#').expect("hex color starts with #");
    assert_eq!(raw.len(), 6, "expected 6 hex digits: {hex}");
    let [_, r, g, b] = u32::from_str_radix(raw, 16)
        .expect("valid hex digits")
        .to_be_bytes();
    Color::Rgb(r, g, b)
}

#[given("the terminal requests NO_COLOR mode")]
fn request_no_color(world: &mut BehaviorWorld) {
    let case = world.case();
    case.app.settings.display.no_color = true;
    case.paint();
}

#[given("the terminal is limited to 256 colors")]
fn limit_256_colors(world: &mut BehaviorWorld) {
    let case = world.case();
    case.app.settings.display.truecolor = false;
    case.paint();
}

#[given(expr = "a workspace theme file {string} with panel background {string}")]
fn workspace_theme_file(world: &mut BehaviorWorld, file: String, hex: String) {
    let case = world.case();
    let config = case.root.path().join("config");
    let themes_dir = config.join("themes");
    std::fs::create_dir_all(&themes_dir).unwrap();
    let stem = Path::new(&file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("custom");
    let yaml = format!("name: {stem}\ncolors:\n  panel_bg: \"{hex}\"\n");
    std::fs::write(themes_dir.join(&file), yaml).unwrap();
    case.app.settings.persistence = crate::history::Persistence::File(config.join("settings.yaml"));
}

#[given(expr = "the {string} theme is active")]
fn activate_theme(world: &mut BehaviorWorld, name: String) {
    let case = world.case();
    crate::ops::menu::settings::choose_theme(&mut case.app, &name).unwrap();
    case.paint();
}

#[when(expr = "I choose the {string} theme from Colors")]
fn choose_theme_from_colors(world: &mut BehaviorWorld, name: String) {
    let case = world.case();
    crate::ops::menu::settings::open(&mut case.app, SettingsPage::Colors);
    case.paint();
    let (selected, target) = choice_indices(&case.app.overlay, &name);
    step_choices(case, selected, target);
    case.press("Enter");
}

fn choice_indices(overlay: &Overlay, name: &str) -> (usize, usize) {
    let Overlay::MenuDialog(dialog) = overlay else {
        panic!("expected open Colors choice dialog");
    };
    let MenuDialog::Choices { rows, selected, .. } = dialog.as_ref() else {
        panic!("expected MenuDialog::Choices");
    };
    let target = rows
        .iter()
        .position(|row| row.label == name)
        .unwrap_or_else(|| panic!("theme {name:?} missing from Colors list"));
    (*selected, target)
}

fn step_choices(case: &mut super::Case, selected: usize, target: usize) {
    let (key, steps) = if target >= selected {
        ("Down", target - selected)
    } else {
        ("Up", selected - target)
    };
    for _ in 0..steps {
        case.press(key);
    }
}

#[then(expr = "the rendered screen uses background color {string}")]
fn uses_background_color(world: &mut BehaviorWorld, hex: String) {
    let color = parse_hex(&hex);
    assert!(
        world
            .case()
            .screen
            .snapshot_cells()
            .iter()
            .any(|cell| cell.bg == color),
        "expected cell with background {color:?}"
    );
}

#[then(expr = "the rendered screen uses indexed color {int}")]
fn uses_indexed_color(world: &mut BehaviorWorld, index: u8) {
    let expected = Color::Indexed(index);
    assert!(
        world
            .case()
            .screen
            .snapshot_cells()
            .iter()
            .any(|cell| cell.bg == expected || cell.fg == expected),
        "expected cell using indexed color {index}"
    );
}

#[then("no rendered cell carries an explicit color")]
fn no_explicit_color(world: &mut BehaviorWorld) {
    let bad: Vec<_> = world
        .case()
        .screen
        .snapshot_cells()
        .into_iter()
        .filter(|cell| cell.fg != Color::Reset || cell.bg != Color::Reset)
        .take(5)
        .collect();
    assert!(
        bad.is_empty(),
        "found colored cells in NO_COLOR mode: {bad:?}"
    );
}

#[then("the rendered screen marks highlighted controls with the reversed attribute")]
fn reversed_highlights(world: &mut BehaviorWorld) {
    assert!(
        world
            .case()
            .screen
            .snapshot_cells()
            .iter()
            .any(|cell| cell.modifier.contains(Modifier::REVERSED)),
        "expected reversed modifier on highlighted controls"
    );
}
