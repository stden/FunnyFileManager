//! Purpose: The colour schemes built into the program.

use ratatui::style::Color;

use super::{Palette, Slot};

mod classic;
mod far;
mod own;

type Table = &'static [(Slot, Color)];

/// The name theme files give Far's scheme. It is not in [`names`]: the Colors
/// setting already offers it as `blue`.
pub const BASE: &str = "far";

/// A scheme is its tables applied in order, so a variant lists only what it
/// changes.
const TABLES: [(&str, &[Table]); 7] = [
    (BASE, &[&far::FAR]),
    (
        "dos-navigator",
        &[&classic::NORTON_COMMANDER, &classic::DOS_NAVIGATOR],
    ),
    ("norton-commander", &[&classic::NORTON_COMMANDER]),
    ("volkov-commander", &[&classic::NORTON_COMMANDER]),
    (
        "midnight-commander",
        &[&classic::NORTON_COMMANDER, &classic::MIDNIGHT_COMMANDER],
    ),
    ("light", &[&own::LIGHT]),
    ("high-contrast", &[&own::HIGH_CONTRAST]),
];

/// The built-in themes a user chooses from.
pub fn names() -> impl Iterator<Item = &'static str> {
    TABLES
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| *name != BASE)
}

#[must_use]
pub fn find(name: &str) -> Option<Palette> {
    TABLES
        .iter()
        .find(|(found, _)| *found == name)
        .map(|(_, tables)| Palette::from_tables(tables))
}

#[cfg(test)]
mod tests;
