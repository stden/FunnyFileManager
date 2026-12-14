//! Purpose: The folder shortcuts dialog: the ten bookmark slots as a list.
//!
//! State only: the operations that fill it live in `ops`, and the keys that
//! move through it in `popup`.

use super::BookmarkSlot;

/// Which slot carries the cursor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShortcutList {
    pub cursor: usize,
}

impl ShortcutList {
    /// The slot currently under the cursor, clamped within `0..=9`.
    #[must_use]
    pub fn slot(&self) -> BookmarkSlot {
        BookmarkSlot::from_usize(self.cursor.min(BookmarkSlot::COUNT - 1)).unwrap_or_default()
    }

    /// Moves the cursor to `index`, clamped within `0..=9`.
    pub fn select(&mut self, index: usize) {
        self.cursor = index.min(BookmarkSlot::COUNT - 1);
    }

    /// Moves the cursor by `delta` rows, clamped within `0..=9`.
    pub fn move_by(&mut self, delta: isize) {
        let next = self.cursor.saturating_add_signed(delta);
        self.select(next);
    }
}

#[cfg(test)]
mod tests;
