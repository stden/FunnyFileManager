//! Keyboard hints stay visible on both light dialogs and dark panels.

use ratatui::style::{Modifier, Style};

use super::{
    BACKGROUND, DIALOG_BG, DIALOG_FG, DIALOG_FOCUS_BG, FIELD_BG, HIGHLIGHT_BG, HOTKEY, MENU_BG,
    WARNING_FOCUS_BG,
};

pub(in crate::ui) fn hotkey_style(base: Style) -> Style {
    let background = base.bg.unwrap_or(BACKGROUND);
    let black_on = [
        DIALOG_BG,
        FIELD_BG,
        MENU_BG,
        HIGHLIGHT_BG,
        DIALOG_FOCUS_BG,
        WARNING_FOCUS_BG,
    ];
    let foreground = if black_on.contains(&background) {
        DIALOG_FG
    } else {
        HOTKEY
    };
    base.fg(foreground)
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
}

#[cfg(test)]
mod tests;
