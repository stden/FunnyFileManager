//! Purpose: Bounded `%TEMP%` measurement and safe symlink-free cleanup.

use std::fs;
use std::io;
use std::path::Path;

fn plain_metadata(path: &Path) -> Option<fs::Metadata> {
    fs::symlink_metadata(path)
        .ok()
        .filter(|meta| !meta.is_symlink())
}

/// Measures total file bytes under `root` without following symlinks, capped at `max_entries`.
#[must_use]
pub(super) fn measure_dir_bytes(root: &Path, max_entries: usize) -> u64 {
    let mut stack = vec![root.to_path_buf()];
    let mut total = 0_u64;
    let mut seen = 0_usize;
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            seen += 1;
            if seen > max_entries {
                return total;
            }
            let Some(meta) = plain_metadata(&entry.path()) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

/// Deletes unlocked files and folders inside `root` without following symlinks, returning reclaimed bytes.
pub(super) fn clean_temp_dir(root: &Path) -> io::Result<u64> {
    let entries = fs::read_dir(root)?;
    let mut reclaimed = 0_u64;
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(meta) = plain_metadata(&path) else {
            continue;
        };
        reclaimed = reclaimed.saturating_add(remove_entry(&path, meta.is_dir()));
    }
    Ok(reclaimed)
}

fn remove_entry(path: &Path, is_dir: bool) -> u64 {
    if is_dir {
        let bytes = measure_dir_bytes(path, 2_000);
        if fs::remove_dir_all(path).is_ok() {
            bytes
        } else {
            0
        }
    } else if let Ok(meta) = fs::symlink_metadata(path) {
        let len = meta.len();
        if fs::remove_file(path).is_ok() {
            len
        } else {
            0
        }
    } else {
        0
    }
}

#[cfg(test)]
mod tests;
