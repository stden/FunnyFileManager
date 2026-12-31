//! Give the interactive UI a scoped font controller before measuring the terminal.
use super::{App, Input};
use crate::font::Host;

pub(super) fn attach(app: &App, input: &Input) -> Host {
    if !matches!(input, Input::Live(_)) {
        return Host::Detached;
    }
    let explicit = app
        .settings
        .values()
        .contains_key(&crate::menu::SettingsPage::FontSize);
    Host::attach(app.settings.font_size(), explicit)
}

#[cfg(windows)]
pub(super) fn install_profile() -> std::io::Result<()> {
    use crate::{
        menu::SettingsPage,
        models::settings::{OptionsSection, Settings},
    };
    let mut settings = Settings::default();
    if let Some(path) = crate::config::Settings::path() {
        if let Some(stored) = crate::config::document::read(&path)? {
            let section: OptionsSection = stored.parse()?;
            if let Some(value) = section.options.0.get(&SettingsPage::FontSize) {
                settings
                    .set(SettingsPage::FontSize, value)
                    .map_err(std::io::Error::other)?;
            }
        }
    }
    crate::font::profile::Profile::current()?.install(settings.font_size())
}
