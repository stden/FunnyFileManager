//! Purpose: Choosing a theme in the Colors list and keeping it between sessions.

use super::*;
use crate::config::themes::{builtin, Slot};
use crate::models::{ChoiceTarget, MenuDialog, Overlay};
use ratatui::style::Color;

const OCEAN: &str = "name: ocean\ncolors:\n  panel_bg: \"#002b36\"\n";

fn session(temp: &tempfile::TempDir, settings: &str) -> io::Result<(App, PathBuf)> {
    let path = temp.path().join("ffm").join("settings.yaml");
    write_file(&path, settings)?;
    write_file(&temp.path().join("ffm/themes/ocean.yaml"), OCEAN)?;
    let mut app = app_in(temp)?;
    load(&mut app, &path)?;
    Ok((app, path))
}

/// The labels of the open Colors list and the row under its cursor.
fn listed(app: &App) -> (Vec<&str>, usize) {
    let Overlay::MenuDialog(dialog) = &app.overlay else {
        panic!("no list is open");
    };
    let MenuDialog::Choices { rows, selected, .. } = dialog.as_ref() else {
        panic!("not a list");
    };
    (
        rows.iter().map(|row| row.label.as_str()).collect(),
        *selected,
    )
}

fn pick(app: &mut App, name: &str) -> io::Result<()> {
    open(app, SettingsPage::Colors);
    super::super::super::choose(app, ChoiceTarget::Theme(name.to_owned()))
}

#[test]
fn colors_lists_the_classic_the_built_in_and_the_user_themes() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    let (mut app, _) = session(&temp, "options:\n  Colors: gray\n")?;
    open(&mut app, SettingsPage::Colors);
    let (labels, selected) = listed(&app);
    assert_eq!(
        labels,
        [
            "blue",
            "black",
            "gray",
            "dos-navigator",
            "norton-commander",
            "volkov-commander",
            "midnight-commander",
            "light",
            "high-contrast",
            "ocean",
        ]
    );
    assert_eq!(selected, 2, "the cursor starts on the colours in use");
    Ok(())
}

#[test]
fn a_chosen_theme_applies_at_once_and_returns_after_a_restart() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    let (mut app, path) = session(&temp, "colors:\n  theme: Grey\noptions:\n  Colors: black\n")?;
    assert_eq!(app.settings.palette(), None);
    pick(&mut app, "ocean")?;
    assert_eq!(
        app.settings
            .palette()
            .map(|palette| palette.get(Slot::PanelBg)),
        Some(Color::Rgb(0, 43, 54))
    );
    assert_eq!(app.settings.saved_theme(), "", "not saved yet");
    save(&mut app)?;
    assert_eq!(app.settings.saved_theme(), "ocean");
    let stored = fs::read_to_string(&path)?;
    assert!(stored.contains("theme: ocean"), "{stored}");
    assert!(stored.contains("Colors: black"), "{stored}");
    let typed = crate::config::Settings::load_from(&path)?;
    assert_eq!(typed.colors.theme, crate::config::Theme::Grey);

    let mut next = app_in(&temp)?;
    load(&mut next, &path)?;
    open(&mut next, SettingsPage::Colors);
    assert_eq!(listed(&next).1, 9);
    assert!(next.settings.palette().is_some());
    Ok(())
}

#[test]
fn a_classic_colour_replaces_a_chosen_theme() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    let (mut app, path) = session(&temp, "theme: light\n")?;
    assert_eq!(app.settings.palette(), builtin("light"));
    choose_theme(&mut app, "gray")?;
    assert_eq!(app.settings.palette(), None);
    assert_eq!(app.settings.get(SettingsPage::Colors), "gray");
    save(&mut app)?;
    let stored = fs::read_to_string(&path)?;
    assert!(stored.contains("theme: classic"), "{stored}");
    Ok(())
}

#[test]
fn a_theme_file_with_a_mistake_is_reported_and_the_default_colours_stay() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    write_file(
        &temp.path().join("ffm/themes/broken.yaml"),
        "name: broken\ncolors:\n  panel_bg: navy\n",
    )?;
    let (app, _) = session(&temp, "theme: broken\n")?;
    let status = app.status.to_string();
    assert!(
        status.contains("broken.yaml: colors.panel_bg: \"navy\""),
        "{status}"
    );
    assert_eq!(app.settings.palette(), None);
    assert_eq!(app.settings.theme(), "broken", "the choice is kept");
    Ok(())
}

#[test]
fn a_chosen_theme_that_is_gone_is_reported() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    let (app, _) = session(&temp, "theme: removed\n")?;
    let status = app.status.to_string();
    assert!(
        status.contains("theme \"removed\" is not available"),
        "{status}"
    );
    Ok(())
}

#[test]
fn a_terminal_without_truecolor_gets_the_nearest_of_256_colours() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    let (mut app, _) = session(&temp, "theme: ocean\n")?;
    app.settings.display = Display {
        no_color: false,
        truecolor: false,
    };
    assert_eq!(
        app.settings
            .palette()
            .map(|palette| palette.get(Slot::PanelBg)),
        Some(Color::Indexed(234))
    );
    Ok(())
}

#[test]
fn classic_color_without_theme_and_parentless_settings_path_stay_clean() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    let mut app = app_in(&temp)?;
    assert_eq!(app.settings.theme(), "");
    choose_theme(&mut app, "blue")?;
    assert_eq!(app.settings.theme(), "");
    assert_eq!(app.settings.get(SettingsPage::Colors), "blue");
    restore_themes(&mut app, Path::new(""));
    assert_eq!(app.settings.themes.names().count(), 0);
    Ok(())
}
