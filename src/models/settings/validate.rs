//! Purpose: Input validation for each Options settings page.

use crate::command::language::SettingsPage;
use crate::models::PanelView;

const CODE_PAGES: [&str; 5] = [
    "UTF-8",
    "UTF-16LE",
    "UTF-16BE",
    "Windows-1251",
    "Windows-1252",
];

pub(super) fn validate(page: SettingsPage, text: &str) -> Result<(), String> {
    use SettingsPage as P;
    match page {
        P::Panel
        | P::Interface
        | P::Dialog
        | P::Menu
        | P::AutoComplete
        | P::Information
        | P::Confirmations
        | P::Highlighting => one_of(text, &["on", "off"]),
        P::System => number(text, 1_000_000),
        P::Tree => number(text, 256),
        P::PluginManager => number(text, 3600),
        P::CommandLine => number(text, 500),
        P::Viewer | P::Editor => number(text, 16),
        P::Colors => one_of(text, &["blue", "black", "gray"]),
        P::Images => one_of(text, &["auto", "halfblocks", "iterm2", "kitty", "sixel"]),
        P::FontSize
            if text != "system" && !text.parse::<u16>().is_ok_and(|pt| (8..=36).contains(&pt)) =>
        {
            Err("Enter a whole number from 8 to 36 or system".to_owned())
        }
        P::PanelModes => one_of(text, &PanelView::ALL.map(PanelView::label)),
        P::CodePages => one_of(text, &CODE_PAGES),
        P::Descriptions if text.is_empty() || text.contains(['/', '\\']) => {
            Err("Enter one filename".to_owned())
        }
        _ => Ok(()),
    }
}

fn one_of(text: &str, values: &[&str]) -> Result<(), String> {
    if values.contains(&text) {
        Ok(())
    } else {
        Err(format!("Choose {}", values.join(", ")))
    }
}

fn number(text: &str, maximum: usize) -> Result<(), String> {
    if text
        .parse::<usize>()
        .is_ok_and(|value| (1..=maximum).contains(&value))
    {
        Ok(())
    } else {
        Err(format!("Enter a number from 1 to {maximum}"))
    }
}
