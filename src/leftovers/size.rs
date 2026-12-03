//! Purpose: Measures what a leftover occupies and formats a byte count for people.

use std::fs;
use std::io;
use std::path::Path;

const STEP: u128 = 1024;
const LARGER_UNITS: [&str; 4] = ["KiB", "MiB", "GiB", "TiB"];

/// Bytes under `path`. Symlinks count as their own length and are not followed.
pub(super) fn size_of(path: &Path) -> io::Result<u64> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() {
        return Ok(metadata.len());
    }
    let mut total = 0;
    for entry in fs::read_dir(path)? {
        total += size_of(&entry?.path())?;
    }
    Ok(total)
}

/// Formats `bytes` in the largest unit that keeps the number under 1024, to one decimal
/// place, rounded down. Works in tenths of the current unit, so it needs no floats.
pub(super) fn human_size(bytes: u64) -> String {
    let mut tenths = u128::from(bytes) * 10;
    let mut label = "B";
    for next in LARGER_UNITS {
        if tenths < STEP * 10 {
            break;
        }
        tenths /= STEP;
        label = next;
    }
    format!("{}.{} {label}", tenths / 10, tenths % 10)
}
