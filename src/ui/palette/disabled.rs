//! Inactive controls remain readable and lose their actionable emphasis.

use ratatui::style::{Color, Modifier, Style};

use super::{
    BACKGROUND, DIALOG_BG, DIALOG_FG, DIALOG_FOCUS_BG, DISABLED_FG, FIELD_BG, HIGHLIGHT_BG,
    MENU_BAR_BG, MENU_BG, WARNING_FOCUS_BG,
};

const ON_LIGHT: Color = Color::Rgb(72, 72, 72);

pub(in crate::ui) fn disabled_style(base: Style) -> Style {
    let background = base.bg.unwrap_or(BACKGROUND);
    let foreground = if [DIALOG_BG, HIGHLIGHT_BG, WARNING_FOCUS_BG].contains(&background) {
        ON_LIGHT
    } else if [FIELD_BG, MENU_BG, MENU_BAR_BG, DIALOG_FOCUS_BG].contains(&background) {
        DIALOG_FG
    } else {
        DISABLED_FG
    };
    base.fg(foreground)
        .remove_modifier(Modifier::BOLD | Modifier::UNDERLINED | Modifier::DIM)
        .add_modifier(Modifier::ITALIC)
}
