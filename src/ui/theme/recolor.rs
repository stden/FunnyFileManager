//! Purpose: A drawn frame translated from the interface's own colours into a
//! theme's, or into attributes alone for `NO_COLOR`.

use ratatui::{
    buffer::{Buffer, Cell},
    style::{Color, Modifier},
};

use super::super::{dialog::dimmed, palette};
use crate::config::themes::{Palette, Slot};

/// The grounds a theme colours, for telling a shadow over one of them.
const GROUNDS: [Color; 10] = [
    palette::BACKGROUND,
    palette::HIGHLIGHT_BG,
    palette::CURSOR_BG,
    palette::KEYBAR_BG,
    palette::MENU_BAR_BG,
    palette::MENU_BG,
    palette::DIALOG_BG,
    palette::FIELD_BG,
    palette::DIALOG_FOCUS_BG,
    palette::WARNING_BG,
];

/// Colour every cell drawn on one of the interface's grounds as `theme` says.
/// Other cells, the console and pictures among them, keep their colours.
pub(in crate::ui) fn recolor(buffer: &mut Buffer, theme: &Palette) {
    for cell in &mut buffer.content {
        if is_picture(cell) || holds_image_id(cell) {
            continue;
        }
        if let Some((text, ground)) = slots(cell.fg, cell.bg) {
            cell.set_fg(theme.get(text)).set_bg(theme.get(ground));
        }
    }
}

/// An image is drawn in half blocks whose colours are its pixels.
fn is_picture(cell: &Cell) -> bool {
    matches!(cell.symbol(), "▀" | "▄")
}

/// A kitty placeholder names its image with the colour of its text.
fn holds_image_id(cell: &Cell) -> bool {
    cell.symbol().starts_with('\u{10eeee}')
}

/// The slots of a cell's text and ground.
fn slots(fg: Color, bg: Color) -> Option<(Slot, Slot)> {
    let hotkey = |text, accent| if fg == palette::HOTKEY { accent } else { text };
    let pair = match bg {
        palette::BACKGROUND => (panel_text(fg), Slot::PanelBg),
        palette::HIGHLIGHT_BG => (Slot::TitleFg, Slot::TitleBg),
        palette::CURSOR_BG if fg == palette::MARKED => (Slot::CursorMarked, Slot::CursorBg),
        palette::CURSOR_BG => (Slot::CursorFg, Slot::CursorBg),
        palette::KEYBAR_BG => (Slot::KeybarFg, Slot::KeybarBg),
        palette::MENU_BAR_BG => (hotkey(Slot::MenuFg, Slot::MenuHotkey), Slot::MenuBg),
        palette::MENU_BG => (hotkey(Slot::PopupFg, Slot::MenuHotkey), Slot::PopupBg),
        // A shadow over a named colour is black on black; a selected row
        // shares the black but its text does not.
        palette::MENU_SELECTED_BG if fg != palette::SHADOW => {
            (hotkey(Slot::SelectedFg, Slot::MenuHotkey), Slot::SelectedBg)
        }
        // The key bar numbers each label on the terminal's own black.
        Color::Black if fg == palette::DIRECTORY => (Slot::KeybarNumberFg, Slot::KeybarNumberBg),
        palette::DIALOG_BG => (Slot::DialogFg, Slot::DialogBg),
        palette::FIELD_BG => (Slot::FieldFg, Slot::FieldBg),
        palette::DIALOG_FOCUS_BG | palette::WARNING_FOCUS_BG => (Slot::ButtonFg, Slot::ButtonBg),
        palette::WARNING_BG => (hotkey(Slot::ErrorFg, Slot::ErrorHotkey), Slot::ErrorBg),
        _ if bg == palette::SHADOW || GROUNDS.map(dimmed).contains(&bg) => {
            (Slot::ShadowFg, Slot::ShadowBg)
        }
        _ => return None,
    };
    Some(pair)
}

/// The slot of a text colour on the panel's ground.
fn panel_text(fg: Color) -> Slot {
    match fg {
        palette::FRAME => Slot::PanelFrame,
        palette::FILE => Slot::PanelFile,
        // The information row under the list and the directory tree.
        Color::LightCyan => Slot::PanelInfo,
        palette::DIRECTORY => Slot::PanelDirectory,
        palette::EXECUTABLE => Slot::PanelExecutable,
        palette::HIDDEN => Slot::PanelHidden,
        palette::IGNORED => Slot::PanelIgnored,
        palette::DIRTY_REPO => Slot::PanelDirtyRepo,
        palette::MARKED => Slot::PanelMarked,
        palette::HOTKEY => Slot::PanelHotkey,
        palette::CODE_NORMAL => Slot::CodeText,
        palette::CODE_KEYWORD => Slot::CodeKeyword,
        palette::CODE_STRING => Slot::CodeString,
        palette::CODE_NUMBER => Slot::CodeNumber,
        palette::CODE_COMMENT => Slot::CodeComment,
        palette::CODE_TYPE => Slot::CodeType,
        palette::CODE_TAG => Slot::CodeTag,
        palette::CODE_URL => Slot::CodeUrl,
        _ => Slot::PanelText,
    }
}

/// Drop every colour and show what only colour said with attributes: the
/// cursor and selections reversed, marked entries and input fields underlined.
/// With no colour set, crossterm writes no `ESC[m` that would cancel them.
pub(in crate::ui) fn monochrome(buffer: &mut Buffer) {
    for cell in &mut buffer.content {
        if holds_image_id(cell) {
            continue;
        }
        if cell.bg == palette::MENU_SELECTED_BG && cell.fg != palette::SHADOW {
            cell.modifier.insert(Modifier::REVERSED);
        }
        match cell.bg {
            palette::CURSOR_BG
            | palette::KEYBAR_BG
            | palette::HIGHLIGHT_BG
            | palette::DIALOG_FOCUS_BG
            | palette::WARNING_FOCUS_BG
            | Color::Yellow
            | Color::LightYellow => cell.modifier.insert(Modifier::REVERSED),
            palette::FIELD_BG => cell.modifier.insert(Modifier::UNDERLINED),
            _ => {}
        }
        if cell.fg == palette::MARKED {
            cell.modifier.insert(Modifier::UNDERLINED | Modifier::BOLD);
        }
        cell.set_fg(Color::Reset).set_bg(Color::Reset);
    }
}
