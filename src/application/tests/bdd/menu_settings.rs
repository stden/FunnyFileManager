//! Steps for F9 Options menu settings page interactions.

use super::BehaviorWorld;
use crate::menu::SettingsPage;
use cucumber::{then, when};

const ALL_SETTINGS_PAGES: [SettingsPage; 24] = [
    SettingsPage::System,
    SettingsPage::Panel,
    SettingsPage::Tree,
    SettingsPage::Interface,
    SettingsPage::Language,
    SettingsPage::Plugins,
    SettingsPage::PluginManager,
    SettingsPage::Dialog,
    SettingsPage::Menu,
    SettingsPage::CommandLine,
    SettingsPage::AutoComplete,
    SettingsPage::Information,
    SettingsPage::Masks,
    SettingsPage::Confirmations,
    SettingsPage::PanelModes,
    SettingsPage::Descriptions,
    SettingsPage::FolderDescriptions,
    SettingsPage::Viewer,
    SettingsPage::Editor,
    SettingsPage::CodePages,
    SettingsPage::Colors,
    SettingsPage::FontSize,
    SettingsPage::Highlighting,
    SettingsPage::Images,
];

fn find_settings_page(title: &str) -> SettingsPage {
    ALL_SETTINGS_PAGES
        .into_iter()
        .find(|p| p.title() == title)
        .unwrap_or_else(|| panic!("unknown settings page: {title}"))
}

#[when(expr = "I open the settings page {string}")]
fn open_settings_page(world: &mut BehaviorWorld, page: String) {
    let settings_page = find_settings_page(&page);
    let case = world.case();
    crate::ops::menu::settings::open(&mut case.app, settings_page);
    case.paint();
}

#[then(expr = "the settings prompt value is {string}")]
fn setting_value(world: &mut BehaviorWorld, expected: String) {
    use crate::models::{MenuDialog, MenuPrompt, Overlay};
    let Overlay::MenuDialog(dialog) = &world.case().app.overlay else {
        panic!("expected a settings dialog")
    };
    let MenuDialog::Prompt {
        purpose: MenuPrompt::Settings(_),
        input,
        ..
    } = dialog.as_ref()
    else {
        panic!("expected a settings prompt")
    };
    assert_eq!(input.text(), expected);
}

#[then(expr = "the settings page {string} has value {string}")]
fn settings_page_has_value(world: &mut BehaviorWorld, page: String, expected: String) {
    let settings_page = find_settings_page(&page);
    assert_eq!(world.case().app.settings.get(settings_page), expected);
}
