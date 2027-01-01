//! Purpose: Bounded `%TEMP%` measurement and safe symlink-free cleanup.

use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::values::entry::FileSize;

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryAge {
    Fresh,
    Stale,
}

fn plain_metadata(result: io::Result<fs::Metadata>) -> Option<fs::Metadata> {
    result.ok().filter(|meta| !meta.is_symlink())
}

// TEMP itself can be a link. Checking the children alone would follow it.
fn check_root(root: &Path) -> io::Result<()> {
    if fs::symlink_metadata(root)?.is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Temporary directory is a link",
        ));
    }
    Ok(())
}

/// Measures total file bytes under `root` without following symlinks, capped at `max_entries`.
#[must_use]
pub(super) fn measure_dir_bytes(root: &Path, max_entries: usize) -> FileSize {
    if check_root(root).is_err() {
        return FileSize::from_bytes(0);
    }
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
                return FileSize::from_bytes(total);
            }
            // DirEntry metadata does not follow links and is part of Windows enumeration.
            let Some(meta) = plain_metadata(entry.metadata()) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    FileSize::from_bytes(total)
}

enum CleanOutcome {
    NothingRemoved { first_error: Option<io::Error> },
    Reclaimed(FileSize),
}

impl Default for CleanOutcome {
    fn default() -> Self {
        Self::NothingRemoved { first_error: None }
    }
}

impl CleanOutcome {
    fn record_removed(&mut self, len: u64) {
        let next = match *self {
            Self::NothingRemoved { .. } => len,
            Self::Reclaimed(prev) => prev.bytes().saturating_add(len),
        };
        *self = Self::Reclaimed(FileSize::from_bytes(next));
    }

    fn record_error(&mut self, error: io::Error) {
        if let Self::NothingRemoved {
            first_error: slot @ None,
        } = self
        {
            *slot = Some(error);
        }
    }

    fn finish(self) -> io::Result<FileSize> {
        match self {
            Self::Reclaimed(bytes) => Ok(bytes),
            Self::NothingRemoved {
                first_error: Some(err),
            } => Err(err),
            Self::NothingRemoved { first_error: None } => Ok(FileSize::default()),
        }
    }
}

/// Deletes unlocked stale entries (`>= 24h`) inside `root` without following symlinks.
pub(super) fn clean_temp_dir(root: &Path) -> io::Result<FileSize> {
    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_hours(24))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    clean_temp_dir_older_than(root, cutoff)
}

/// Deletes unlocked entries modified at or before `cutoff` inside `root` without symlinks.
pub(super) fn clean_temp_dir_older_than(root: &Path, cutoff: SystemTime) -> io::Result<FileSize> {
    check_root(root)?;
    let mut outcome = CleanOutcome::default();
    for entry in fs::read_dir(root)?.flatten() {
        clean_entry(&entry.path(), cutoff, &mut outcome);
    }
    outcome.finish()
}

fn clean_entry(path: &Path, cutoff: SystemTime, outcome: &mut CleanOutcome) {
    let Some(meta) = plain_metadata(fs::symlink_metadata(path)) else {
        return;
    };
    let age = if meta.modified().is_ok_and(|mtime| mtime <= cutoff) {
        EntryAge::Stale
    } else {
        EntryAge::Fresh
    };
    if meta.is_dir() {
        clean_subdir(path, age, cutoff, outcome);
    } else if age == EntryAge::Stale {
        remove_temp_file(path, meta.len(), outcome);
    }
}

fn clean_subdir(path: &Path, age: EntryAge, cutoff: SystemTime, outcome: &mut CleanOutcome) {
    match fs::read_dir(path) {
        Ok(entries) => {
            for entry in entries.flatten() {
                clean_entry(&entry.path(), cutoff, outcome);
            }
        }
        Err(err) => {
            outcome.record_error(err);
            return;
        }
    }
    if age == EntryAge::Stale {
        if let Err(err) = fs::remove_dir(path) {
            if err.kind() != io::ErrorKind::DirectoryNotEmpty {
                outcome.record_error(err);
            }
        }
    }
}

fn remove_temp_file(path: &Path, len: u64, outcome: &mut CleanOutcome) {
    match fs::remove_file(path) {
        Ok(()) => outcome.record_removed(len),
        Err(err) => outcome.record_error(err),
    }
}

#[cfg(test)]
mod tests;
