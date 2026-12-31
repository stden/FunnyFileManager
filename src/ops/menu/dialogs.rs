//! Purpose: The menu's own small dialogs — a list of choices to pick from and
//! a one-line prompt — the history and shortcut lists built on them, and what
//! picking a choice does.

use crate::command::language::SettingsPage;
use std::io;

use super::execute;
use crate::{
    lineedit::LineEditor,
    models::{App, ChoiceTarget, MenuChoice, MenuDialog, MenuPrompt, Overlay},
};

pub fn choose(app: &mut App, target: ChoiceTarget) -> io::Result<()> {
    app.close_overlay();
    match target {
        ChoiceTarget::Directory(path) => app.get_active_panel().navigate_to(path)?,
        ChoiceTarget::File(path) => {
            crate::ops::view_path(app, path)?;
        }
        ChoiceTarget::FileLine { path, line } => crate::editor::open_at_line(app, &path, line),
        ChoiceTarget::Command(text) => {
            let line = crate::models::CommandLine {
                line: LineEditor::new(&text),
                ..Default::default()
            };
            app.set_overlay(Overlay::CommandLine(line));
        }
        ChoiceTarget::Menu(command) => execute(app, command),
        ChoiceTarget::Screen(view) => app.view = view,
        ChoiceTarget::Theme(name) => super::settings::choose_theme(app, &name)?,
        ChoiceTarget::Close => {}
        ChoiceTarget::UpdatePackages(plan) => app.package_update = Some(plan),
        ChoiceTarget::RunMaintenance(command) => app.maintenance_request = Some(command),
    }
    Ok(())
}

pub(super) fn prompt(app: &mut App, purpose: MenuPrompt, title: &str, caption: &str, value: &str) {
    app.set_overlay(Overlay::MenuDialog(Box::new(MenuDialog::Prompt {
        purpose,
        title: title.to_owned(),
        caption: caption.to_owned(),
        input: LineEditor::new(value),
    })));
}

pub(super) fn history(app: &mut App) {
    let rows = (0..app.settings.number(SettingsPage::CommandLine))
        .map_while(|offset| app.history.recall(crate::history::RingIndex::new(offset)))
        .map(|text| MenuChoice {
            label: text.to_owned(),
            target: ChoiceTarget::Command(text.to_owned()),
        })
        .collect();
    choices(app, "Command history", rows);
}

pub fn choices(app: &mut App, title: &str, rows: Vec<MenuChoice>) {
    app.set_overlay(Overlay::MenuDialog(Box::new(MenuDialog::Choices {
        title: title.to_owned(),
        rows,
        selected: 0,
    })));
}
