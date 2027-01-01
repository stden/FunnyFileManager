//! Every built-in scheme fills every slot and keeps what a user must tell apart.

use super::super::Slot::{self, *};
use super::*;

/// Foreground slots and the ground each is drawn on.
const TEXT_ON_GROUND: [(Slot, Slot); 35] = [
    (PanelText, PanelBg),
    (PanelFrame, PanelBg),
    (PanelFile, PanelBg),
    (PanelDirectory, PanelBg),
    (PanelExecutable, PanelBg),
    (PanelHidden, PanelBg),
    (PanelIgnored, PanelBg),
    (PanelDirtyRepo, PanelBg),
    (PanelMarked, PanelBg),
    (PanelHotkey, PanelBg),
    (CursorFg, CursorBg),
    (CursorMarked, CursorBg),
    (TitleFg, TitleBg),
    (MenuFg, MenuBg),
    (MenuHotkey, MenuBg),
    (PopupFg, PopupBg),
    (MenuHotkey, PopupBg),
    (SelectedFg, SelectedBg),
    (KeybarNumberFg, KeybarNumberBg),
    (KeybarFg, KeybarBg),
    (PanelInfo, PanelBg),
    (DialogFg, DialogBg),
    (FieldFg, FieldBg),
    (ButtonFg, ButtonBg),
    (ErrorFg, ErrorBg),
    (ErrorHotkey, ErrorBg),
    (ShadowFg, ShadowBg),
    (CodeText, PanelBg),
    (CodeKeyword, PanelBg),
    (CodeString, PanelBg),
    (CodeNumber, PanelBg),
    (CodeComment, PanelBg),
    (CodeType, PanelBg),
    (CodeTag, PanelBg),
    (CodeUrl, PanelBg),
];

/// Pairs that carry meaning only while they differ.
const TOLD_APART: [(Slot, Slot); 5] = [
    (CursorBg, PanelBg),
    (PanelMarked, PanelFile),
    (PanelMarked, PanelDirectory),
    (CursorMarked, CursorFg),
    (SelectedBg, PopupBg),
];

fn all() -> impl Iterator<Item = &'static str> {
    std::iter::once(BASE).chain(names())
}

#[test]
fn every_theme_sets_every_slot() {
    for name in all() {
        let palette = find(name).unwrap();
        for slot in Slot::ALL {
            assert_ne!(palette.get(slot), Color::Reset, "{name}: {}", slot.name());
        }
    }
}

#[test]
fn text_never_takes_the_colour_of_its_ground() {
    for name in all() {
        let palette = find(name).unwrap();
        for (text, ground) in TEXT_ON_GROUND {
            assert_ne!(
                palette.get(text),
                palette.get(ground),
                "{name}: {} on {}",
                text.name(),
                ground.name()
            );
        }
    }
}

#[test]
fn cursor_and_marked_rows_stay_distinguishable() {
    for name in all() {
        let palette = find(name).unwrap();
        for (one, other) in TOLD_APART {
            assert_ne!(
                palette.get(one),
                palette.get(other),
                "{name}: {} and {}",
                one.name(),
                other.name()
            );
        }
    }
}

#[test]
fn an_unknown_name_is_no_theme() {
    assert!(find("no-such-theme").is_none());
}

/// Read from the DOS Navigator 1.51 screenshot in the English Wikipedia.
#[test]
fn dos_navigator_keeps_the_colours_of_its_screenshot() {
    let palette = find("dos-navigator").unwrap();
    for (slot, colour) in [
        (PanelBg, Color::DarkGray),
        (PanelFrame, Color::White),
        (PanelText, Color::LightYellow),
        (PanelFile, Color::Gray),
        (PanelDirectory, Color::White),
        (PanelExecutable, Color::LightCyan),
        (CursorBg, Color::Cyan),
        (CursorFg, Color::Black),
        (TitleBg, Color::Cyan),
        (MenuBg, Color::Gray),
        (MenuFg, Color::Black),
        (MenuHotkey, Color::LightYellow),
        (KeybarNumberBg, Color::Gray),
        (KeybarNumberFg, Color::LightYellow),
        (KeybarBg, Color::Gray),
        (KeybarFg, Color::Black),
        (PanelInfo, Color::LightCyan),
    ] {
        assert_eq!(palette.get(slot), colour, "{}", slot.name());
    }
}
