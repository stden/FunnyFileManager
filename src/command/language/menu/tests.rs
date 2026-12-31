use super::SettingsPage;

const SETTINGS_PAGES: [SettingsPage; 24] = [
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

#[test]
fn every_settings_page_has_a_plain_title() {
    for page in SETTINGS_PAGES {
        let title = page.title();
        assert_ne!(title.len(), 0, "{page:?}");
        assert!(!title.contains('&'), "{title}");
    }
}
