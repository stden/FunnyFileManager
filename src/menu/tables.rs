//! Purpose: the five drop-downs of the menu bar, row for row as Far draws them.

use crate::action::{Action, FileCommand};

use super::Entry;

mod commands;
mod options;
mod panel;

pub(super) use commands::COMMANDS;
pub(super) use options::OPTIONS;
pub(super) use panel::{PANEL, PANEL_RIGHT};

/// What can be done to the files under the cursor.
///
/// Far's eighteen rows, then a group of this program's own: it has a new-file
/// key and an external editor that Far reaches differently, and a menu that
/// omitted them would be a map with roads missing.
pub(super) const FILES: [Entry; 24] = [
    Entry::item("&View", "F3", Action::View),
    Entry::item("&Edit", "F4", Action::Edit),
    Entry::item("&Copy", "F5", Action::Copy),
    Entry::item("&Rename or move", "F6", Action::Move),
    Entry::item("Lin&k", "Alt+F6", Action::File(FileCommand::Link)),
    Entry::item("&Make folder", "F7", Action::Mkdir),
    Entry::item("&Delete", "F8", Action::DeleteConfirm),
    Entry::item("&Wipe", "Alt+Del", Action::File(FileCommand::Wipe)),
    Entry::Separator,
    Entry::item(
        "Add &to archive",
        "Shift+F1",
        Action::File(FileCommand::AddToArchive),
    ),
    Entry::item(
        "E&xtract files",
        "Shift+F2",
        Action::File(FileCommand::Extract),
    ),
    Entry::item(
        "Arc&hive commands",
        "Shift+F3",
        Action::File(FileCommand::ArchiveCommands),
    ),
    Entry::Separator,
    Entry::item(
        "File &attributes",
        "Ctrl+A",
        Action::File(FileCommand::Attributes),
    ),
    Entry::item(
        "A&pply command",
        "Ctrl+G",
        Action::File(FileCommand::ApplyCommand),
    ),
    Entry::item(
        "Descri&be files",
        "Ctrl+Z",
        Action::File(FileCommand::Describe),
    ),
    Entry::Separator,
    Entry::item("Select &group", "Gray +", Action::SelectGroup),
    Entry::item("U&nselect group", "Gray -", Action::UnselectGroup),
    Entry::item("&Invert selection", "Gray *", Action::InvertSelection),
    Entry::item("Re&store selection", "Ctrl+M", Action::RestoreSelection),
    Entry::Separator,
    Entry::item("New &file", "Shift+F4", Action::NewFile),
    Entry::item("Edit with $EDIT&OR", "Alt+F4", Action::EditExternal),
];
