//! Apply individual settings pages to live panel and translation state.

use crate::{menu::SettingsPage, models::App};
use std::{collections::BTreeMap, io, path::Path};

pub(super) fn apply(app: &mut App, page: SettingsPage) -> io::Result<()> {
    match page {
        SettingsPage::Language => {
            app.settings.translations = translations(app.settings.get(page))?;
        }
        SettingsPage::Descriptions => {
            app.left_panel.options.description_file = app.settings.get(page).to_owned();
            app.right_panel.options.description_file = app.settings.get(page).to_owned();
            crate::utils::refresh_panels(app)?;
        }
        SettingsPage::Panel => {
            let hide = !app.settings.enabled(page);
            app.left_panel.options.hide_hidden = hide;
            app.right_panel.options.hide_hidden = hide;
            crate::utils::refresh_panels(app)?;
        }
        SettingsPage::PanelModes => {
            let selected = app.settings.get(page);
            let mode = crate::models::PanelView::ALL
                .into_iter()
                .find(|mode| mode.label() == selected)
                .unwrap_or(crate::models::PanelView::Full);
            crate::ops::panel_details::set_view(&mut app.left_panel, mode)?;
            crate::ops::panel_details::set_view(&mut app.right_panel, mode)?;
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn translations(language: &str) -> io::Result<BTreeMap<String, String>> {
    if language == "English" {
        return Ok(BTreeMap::new());
    }
    read_json(Path::new(language), "Language dictionary")
}

/// Read a language dictionary: a JSON map from label to translation.
fn read_json<T: serde::de::DeserializeOwned>(path: &Path, what: &str) -> io::Result<T> {
    let text = crate::fileload::read_small_file(path, what)?;
    serde_json::from_str(&text).map_err(io::Error::other)
}
