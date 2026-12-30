//! Purpose: Which slot replaces each colour of the interface under a theme, and
//! the cells no pass may change.

use ratatui::{buffer::Buffer, style::Color};

use super::{colours, pair};
use crate::{
    config::themes::{
        builtin, Palette,
        Slot::{self, *},
    },
    ui::palette as p,
};

/// An interface colour on a ground, and the slots that replace them.
const SLOT_OF: [(Color, Color, Slot, Slot); 35] = [
    (p::FRAME, p::BACKGROUND, PanelFrame, PanelBg),
    (p::FILE, p::BACKGROUND, PanelFile, PanelBg),
    (p::DIRECTORY, p::BACKGROUND, PanelDirectory, PanelBg),
    (p::DATA, p::BACKGROUND, PanelText, PanelBg),
    (p::EXECUTABLE, p::BACKGROUND, PanelExecutable, PanelBg),
    (p::HIDDEN, p::BACKGROUND, PanelHidden, PanelBg),
    (p::IGNORED, p::BACKGROUND, PanelIgnored, PanelBg),
    (p::DIRTY_REPO, p::BACKGROUND, PanelDirtyRepo, PanelBg),
    (p::MARKED, p::BACKGROUND, PanelMarked, PanelBg),
    (p::HOTKEY, p::BACKGROUND, PanelHotkey, PanelBg),
    (p::CODE_NORMAL, p::BACKGROUND, CodeText, PanelBg),
    (p::CODE_KEYWORD, p::BACKGROUND, CodeKeyword, PanelBg),
    (p::CODE_STRING, p::BACKGROUND, CodeString, PanelBg),
    (p::CODE_NUMBER, p::BACKGROUND, CodeNumber, PanelBg),
    (p::CODE_COMMENT, p::BACKGROUND, CodeComment, PanelBg),
    (p::CODE_TYPE, p::BACKGROUND, CodeType, PanelBg),
    (p::CODE_TAG, p::BACKGROUND, CodeTag, PanelBg),
    (p::CODE_URL, p::BACKGROUND, CodeUrl, PanelBg),
    (p::HIGHLIGHT_FG, p::HIGHLIGHT_BG, TitleFg, TitleBg),
    (p::CURSOR_FG, p::CURSOR_BG, CursorFg, CursorBg),
    (p::CURSOR_FG, p::KEYBAR_BG, KeybarFg, KeybarBg),
    (Color::LightCyan, p::BACKGROUND, PanelInfo, PanelBg),
    (p::MARKED, p::CURSOR_BG, CursorMarked, CursorBg),
    (p::MENU_FG, p::MENU_BAR_BG, MenuFg, MenuBg),
    (p::HOTKEY, p::MENU_BAR_BG, MenuHotkey, MenuBg),
    (p::DRIVE_FG, p::MENU_BG, PopupFg, PopupBg),
    (
        p::MENU_SELECTED_FG,
        p::MENU_SELECTED_BG,
        SelectedFg,
        SelectedBg,
    ),
    (p::DIRECTORY, Color::Black, KeybarNumberFg, KeybarNumberBg),
    (p::DIALOG_FG, p::DIALOG_BG, DialogFg, DialogBg),
    (p::FIELD_FG, p::FIELD_BG, FieldFg, FieldBg),
    (p::DIALOG_FG, p::DIALOG_FOCUS_BG, ButtonFg, ButtonBg),
    (p::DIALOG_FG, p::WARNING_FOCUS_BG, ButtonFg, ButtonBg),
    (p::WARNING_FG, p::WARNING_BG, ErrorFg, ErrorBg),
    (p::HOTKEY, p::WARNING_BG, ErrorHotkey, ErrorBg),
    (p::SHADOW, p::SHADOW, ShadowFg, ShadowBg),
];

#[test]
fn each_colour_of_the_interface_has_its_slot() {
    let theme = builtin("light").unwrap();
    for (fg, bg, text, ground) in SLOT_OF {
        let mut buffer = Buffer::with_lines(["x"]);
        buffer[(0, 0)].set_fg(fg).set_bg(bg);
        crate::ui::theme::recolor(&mut buffer, &theme);
        assert_eq!(
            colours(&buffer[(0, 0)]),
            pair(&theme, text, ground),
            "{fg:?} on {bg:?}"
        );
    }
}

#[test]
fn a_picture_keeps_its_own_colours_under_a_theme() {
    let mut buffer = Buffer::with_lines(["▀▄"]);
    let navy = p::BACKGROUND;
    buffer.set_style(
        buffer.area,
        ratatui::style::Style::default().fg(navy).bg(navy),
    );
    let before = buffer.clone();
    crate::ui::theme::recolor(&mut buffer, &builtin("light").unwrap());
    assert_eq!(buffer, before);
}

#[test]
fn a_kitty_placeholder_keeps_the_image_id_in_its_colour() {
    let id = Color::Rgb(1, 2, 3);
    let theme = builtin("light").unwrap();
    for pass in [
        |buffer: &mut Buffer, theme: &Palette| crate::ui::theme::recolor(buffer, theme),
        |buffer: &mut Buffer, _: &Palette| crate::ui::theme::monochrome(buffer),
    ] {
        let mut buffer = Buffer::with_lines(["x"]);
        buffer[(0, 0)]
            .set_symbol("\u{10eeee}\u{305}\u{305}")
            .set_fg(id)
            .set_bg(p::BACKGROUND);
        pass(&mut buffer, &theme);
        assert_eq!(buffer[(0, 0)].fg, id);
    }
}
