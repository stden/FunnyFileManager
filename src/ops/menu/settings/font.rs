//! Purpose: Apply saved terminal font-size profile updates when persisting setup.

use std::path::PathBuf;

use crate::{menu::SettingsPage, models::App, status::Status};

pub(super) fn save_status(app: &App, path: PathBuf, font_changed: bool) -> Status {
    if !font_changed {
        return Status::SetupSaved(path);
    }
    match app.live.font.saved(app.settings.font_size()) {
        Ok(Some(message)) => Status::CommandOutput(message.to_owned()),
        Ok(None) => Status::SetupSaved(path),
        Err(error) => Status::Error(format!("Settings saved. Font profile failed: {error}")),
    }
}

pub(super) fn preview_message(
    app: &App,
    page: SettingsPage,
    settings: &crate::models::settings::Settings,
) -> std::io::Result<String> {
    if page == SettingsPage::FontSize {
        Ok(app.live.font.preview(settings.font_size())?.to_owned())
    } else {
        Ok("Setting applied. Use Save setup to keep it for the next session.".to_owned())
    }
}
