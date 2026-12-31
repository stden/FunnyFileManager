//! Steps for F9 Options menu settings page interactions.

use super::BehaviorWorld;
use crate::menu::SettingsPage;
use cucumber::{then, when};

#[when(expr = "I open the settings page {string}")]
fn open_settings_page(world: &mut BehaviorWorld, page: String) {
    let settings_page = all_settings_pages()
        .into_iter()
        .find(|p| p.title() == page)
        .unwrap_or_else(|| panic!("unknown settings page: {page}"));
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

fn all_settings_pages() -> Vec<SettingsPage> {
    use SettingsPage::{
        AutoComplete, CodePages, Colors, CommandLine, Confirmations, Descriptions, Dialog, Editor,
        FolderDescriptions, FontSize, Highlighting, Information, Interface, Language, Masks, Menu,
        Panel, PanelModes, PluginManager, Plugins, System, Tree, Viewer,
    };
    vec![
        System,
        Panel,
        Tree,
        Interface,
        Language,
        Plugins,
        PluginManager,
        Dialog,
        Menu,
        CommandLine,
        AutoComplete,
        Information,
        Masks,
        Confirmations,
        PanelModes,
        Descriptions,
        FolderDescriptions,
        Viewer,
        Editor,
        CodePages,
        Colors,
        FontSize,
        Highlighting,
    ]
}
