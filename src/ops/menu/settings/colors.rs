//! Purpose: The Colors list: the classic colours and the themes.

use std::{io, path::Path};

use crate::{
    config::themes::{builtin_names, Catalog},
    menu::SettingsPage,
    models::{settings::specification, App, ChoiceTarget, MenuChoice, MenuDialog, Overlay},
    status::Status,
};

use super::{applied, submit};

/// The values of the Colors page, offered in the list before the themes.
const CLASSIC_COLORS: [&str; 3] = ["blue", "black", "gray"];

/// List the classic colours and the themes, the theme files read anew.
pub(super) fn open_colors(app: &mut App) {
    let folder = app.settings.persistence.file().and_then(Path::parent);
    if let Some(folder) = folder.map(|parent| parent.join("themes")) {
        reload_themes(app, &folder);
    }
    let names: Vec<String> = CLASSIC_COLORS
        .into_iter()
        .chain(builtin_names())
        .map(str::to_owned)
        .chain(app.settings.themes.names().map(str::to_owned))
        .collect();
    let current = if app.settings.palette().is_some() {
        app.settings.theme()
    } else {
        app.settings.get(SettingsPage::Colors)
    };
    let selected = names.iter().position(|name| *name == current).unwrap_or(0);
    let rows = names
        .into_iter()
        .map(|name| MenuChoice {
            label: name.clone(),
            target: ChoiceTarget::Theme(name),
        })
        .collect();
    app.set_overlay(Overlay::MenuDialog(Box::new(MenuDialog::Choices {
        title: specification(SettingsPage::Colors).0.to_owned(),
        rows,
        selected,
    })));
}

/// Read the themes beside the settings file just loaded and report a chosen one
/// that is not among them.
pub(super) fn restore_themes(app: &mut App, settings_file: &Path) {
    if let Some(folder) = settings_file.parent() {
        reload_themes(app, &folder.join("themes"));
    }
    let theme = app.settings.theme();
    let missing = !theme.is_empty() && theme != "classic" && app.settings.palette().is_none();
    if missing && !matches!(app.status, Status::Error(_)) {
        let message = format!("Themes: theme {theme:?} is not available");
        app.set_status(Status::Error(message));
    }
}

fn reload_themes(app: &mut App, dir: &Path) {
    let (themes, problems) = Catalog::load(dir);
    app.settings.themes = themes;
    if !problems.is_empty() {
        app.set_status(Status::Error(format!("Themes: {}", problems.join("; "))));
    }
}

pub fn choose_theme(app: &mut App, name: &str) -> io::Result<()> {
    if CLASSIC_COLORS.contains(&name) {
        if !app.settings.theme().is_empty() {
            app.settings.set_theme("classic");
        }
        return submit(app, SettingsPage::Colors, name);
    }
    app.settings.set_theme(name);
    applied(app);
    Ok(())
}
