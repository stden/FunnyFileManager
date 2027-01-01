//! File persistence for bookmark slots (`<data>/ffm/bookmarks`).

use std::{
    io,
    path::{Path, PathBuf},
};

use super::{BookmarkSlot, Slots};
use crate::file_write::SyncPolicy;

const FILE: &str = "bookmarks";

/// Reads saved slots from `file`, skipping any malformed or relative line.
pub(super) fn read_slots(file: &Path) -> Slots {
    let mut slots: Slots = std::array::from_fn(|_| None);
    let text = crate::fileload::read_small_file(file, "bookmarks").unwrap_or_default();
    for (slot, path) in text.lines().filter_map(parse_line) {
        super::put(&mut slots, slot, Some(path));
    }
    slots
}

/// Persists `slots` atomically to `file` with owner-only permissions.
pub(super) fn save_slots(file: &Path, slots: &Slots) -> io::Result<()> {
    if let Some(dir) = file.parent() {
        crate::file_write::create_dirs_owner_only(dir)?;
    }
    let mut text = String::new();
    for (slot, path) in slots.iter().enumerate() {
        let Some(path) = path.as_deref().map(Path::to_string_lossy) else {
            continue;
        };
        if path.contains(['\n', '\r']) {
            continue;
        }
        text.push_str(&slot.to_string());
        text.push(' ');
        text.push_str(&path);
        text.push('\n');
    }
    crate::file_write::replace_owner_only(file, FILE, &text, SyncPolicy::Always)
}

fn parse_line(line: &str) -> Option<(BookmarkSlot, PathBuf)> {
    let (digit, path) = line.split_once(' ')?;
    let slot = BookmarkSlot::from_usize(digit.parse().ok()?).ok()?;
    let path = PathBuf::from(path);
    path.is_absolute().then_some((slot, path))
}
