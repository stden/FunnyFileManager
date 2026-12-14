//! Purpose: Folder bookmark hotkeys on the panels: `Ctrl+Shift+0..9` to set
//! and `Ctrl+Alt+0..9` to jump to a stored directory slot.

use crate::action::{Action, KeyChord};
use crate::keymap::chords::{alt, ch, ctrl, shift};
use crate::keymap::Origin::FarSame;
use crate::keymap::{row, Group, Row};
use crate::models::BookmarkSlot;

const fn slot(n: u8) -> BookmarkSlot {
    match BookmarkSlot::new(n) {
        Ok(slot) => slot,
        Err(_) => BookmarkSlot::DEFAULT_ZERO,
    }
}

const fn set_row(name: &'static str, n: u8, chords: &'static [KeyChord]) -> Row<Action> {
    row(name, Action::BookmarkSet(slot(n)), chords).note(FarSame, "Set folder bookmark")
}

const fn go_row(name: &'static str, n: u8, chords: &'static [KeyChord]) -> Row<Action> {
    row(name, Action::BookmarkGo(slot(n)), chords).note(FarSame, "Jump to folder bookmark")
}

pub(super) const BOOKMARKS: Group<Action> = Group {
    title: "Folder bookmarks",
    rows: &[
        set_row("bookmark_set_0", 0, &[ctrl(shift(ch('0')))]),
        set_row("bookmark_set_1", 1, &[ctrl(shift(ch('1')))]),
        set_row("bookmark_set_2", 2, &[ctrl(shift(ch('2')))]),
        set_row("bookmark_set_3", 3, &[ctrl(shift(ch('3')))]),
        set_row("bookmark_set_4", 4, &[ctrl(shift(ch('4')))]),
        set_row("bookmark_set_5", 5, &[ctrl(shift(ch('5')))]),
        set_row("bookmark_set_6", 6, &[ctrl(shift(ch('6')))]),
        set_row("bookmark_set_7", 7, &[ctrl(shift(ch('7')))]),
        set_row("bookmark_set_8", 8, &[ctrl(shift(ch('8')))]),
        set_row("bookmark_set_9", 9, &[ctrl(shift(ch('9')))]),
        go_row("bookmark_go_0", 0, &[ctrl(alt(ch('0')))]),
        go_row("bookmark_go_1", 1, &[ctrl(alt(ch('1')))]),
        go_row("bookmark_go_2", 2, &[ctrl(alt(ch('2')))]),
        go_row("bookmark_go_3", 3, &[ctrl(alt(ch('3')))]),
        go_row("bookmark_go_4", 4, &[ctrl(alt(ch('4')))]),
        go_row("bookmark_go_5", 5, &[ctrl(alt(ch('5')))]),
        go_row("bookmark_go_6", 6, &[ctrl(alt(ch('6')))]),
        go_row("bookmark_go_7", 7, &[ctrl(alt(ch('7')))]),
        go_row("bookmark_go_8", 8, &[ctrl(alt(ch('8')))]),
        go_row("bookmark_go_9", 9, &[ctrl(alt(ch('9')))]),
    ],
};

#[cfg(test)]
mod tests;
