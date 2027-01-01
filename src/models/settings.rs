//! Validated settings values and the production configuration location.

use crate::command::language::SettingsPage;
use crate::config::themes::{to_256, Catalog, Display, Palette};
use std::collections::BTreeMap;

mod page_values;
mod spec;
pub use page_values::{nest_legacy_pages, OptionsSection, PageValues};
pub use spec::specification;
use spec::validate;

#[derive(Debug, Clone, Default)]
pub struct Settings {
    values: BTreeMap<SettingsPage, String>,
    /// The values as of the last load or save of the settings file: a save
    /// writes only the pages changed since, and keeps the file's others.
    saved: BTreeMap<SettingsPage, String>,
    /// The theme chosen in Colors: empty or `classic` leaves the Colors page
    /// in charge.
    theme: String,
    saved_theme: String,
    pub themes: Catalog,
    pub display: Display,
    pub translations: BTreeMap<String, String>,
    pub persistence: crate::history::Persistence,
}

impl Settings {
    #[must_use]
    pub fn translate<'a>(&'a self, label: &'a str) -> &'a str {
        self.translations.get(label).map_or(label, String::as_str)
    }
    #[must_use]
    pub fn with_file(path: std::path::PathBuf) -> Self {
        Self {
            persistence: crate::history::Persistence::File(path),
            ..Self::default()
        }
    }
    #[must_use]
    pub fn get(&self, page: SettingsPage) -> &str {
        self.values
            .get(&page)
            .map_or_else(|| specification(page).1, String::as_str)
    }

    pub fn set(&mut self, page: SettingsPage, text: &str) -> Result<(), String> {
        let text = text.trim();
        validate(page, text)?;
        self.values.insert(page, text.to_owned());
        Ok(())
    }

    #[must_use]
    pub fn enabled(&self, page: SettingsPage) -> bool {
        self.get(page) == "on"
    }

    #[must_use]
    pub fn number(&self, page: SettingsPage) -> usize {
        self.get(page).parse().unwrap_or(1)
    }

    /// Validated point size, or `None` to keep the host terminal's font.
    #[must_use]
    pub(crate) fn font_size(&self) -> Option<u16> {
        self.get(SettingsPage::FontSize).parse().ok()
    }

    #[must_use]
    pub fn values(&self) -> &BTreeMap<SettingsPage, String> {
        &self.values
    }

    /// The values as of the last load or save of the settings file.
    #[must_use]
    pub fn saved_values(&self) -> &BTreeMap<SettingsPage, String> {
        &self.saved
    }

    #[must_use]
    pub fn theme(&self) -> &str {
        &self.theme
    }

    #[must_use]
    pub fn saved_theme(&self) -> &str {
        &self.saved_theme
    }

    pub fn set_theme(&mut self, name: &str) {
        name.clone_into(&mut self.theme);
    }

    /// The chosen theme as this terminal can show it.
    #[must_use]
    pub fn palette(&self) -> Option<Palette> {
        let palette = self.themes.find(&self.theme)?;
        Some(if self.display.truecolor {
            palette
        } else {
            palette.map(to_256)
        })
    }

    /// Record that the settings file now holds these values: call after a
    /// load or a save.
    pub fn mark_saved(&mut self) {
        self.saved.clone_from(&self.values);
        self.saved_theme.clone_from(&self.theme);
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_descriptions;
