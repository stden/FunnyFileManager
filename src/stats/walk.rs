//! Purpose: The bounded walk that measures a tree, and the running tally it
//! folds each subtree into.

use std::fs;
use std::path::Path;

use super::measure::leaf;
use super::{Budget, ChildSize, Coverage, DirectoryStats, Stop, CHILDREN_SHOWN};
use crate::values::entry::FileSize;

mod tally;

#[cfg(test)]
pub(super) use tally::add_kind_tally;
pub(super) use tally::Tally;

#[cfg(test)]
pub(super) fn analyse_within(directory: &Path, mut budget: Budget) -> DirectoryStats {
    analyse_with_budget(directory, &mut budget)
}

pub(super) fn analyse_with_budget(directory: &Path, budget: &mut Budget) -> DirectoryStats {
    let mut children = Vec::new();
    let mut total = Tally::default();
    let Ok(entries) = fs::read_dir(directory) else {
        return fs::read_dir(directory)
            .err()
            .map_or_else(DirectoryStats::default, |e| DirectoryStats::unreadable(&e));
    };
    for entry in entries.flatten() {
        if !budget.spend() {
            break;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let name = entry.file_name();
        if meta.is_dir() {
            let (mut name, mut sub) = (name.to_string_lossy().into_owned(), Tally::default());
            walk(&entry.path(), &mut name, &mut sub, budget);
            children.push(sub.child(name));
            total.directories += 1;
            total.absorb(sub);
        } else {
            record(&mut total, budget, &name.to_string_lossy(), None, &meta);
        }
    }
    summarize(total, children, budget.stop())
}

pub(super) fn summarize(
    mut total: Tally,
    mut children: Vec<ChildSize>,
    stop: Option<Stop>,
) -> DirectoryStats {
    children.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    children.truncate(CHILDREN_SHOWN);
    let by_kind = tally::kind_totals(&total);
    tally::keep_largest(&mut total.largest);
    DirectoryStats {
        total: FileSize::from_bytes(total.size),
        files: total.files,
        directories: total.directories,
        children,
        by_kind,
        largest: total.largest,
        coverage: coverage(stop, total.unread),
    }
}

/// What a walk that ran into `stop` and left `unread` folders unlisted saw.
pub(super) const fn coverage(stop: Option<Stop>, unread: usize) -> Coverage {
    if stop.is_some() {
        Coverage::Partial
    } else if unread > 0 {
        Coverage::Unread(unread)
    } else {
        Coverage::Complete
    }
}

/// Walk one subtree, spending from the shared budget and reusing `prefix` across levels.
pub(super) fn walk(directory: &Path, prefix: &mut String, tally: &mut Tally, budget: &mut Budget) {
    let Ok(entries) = fs::read_dir(directory) else {
        tally.unread += 1;
        return;
    };
    for entry in entries.flatten() {
        if !budget.spend() {
            return;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let raw_name = entry.file_name();
        let name = raw_name.to_string_lossy();
        if name == ".git" {
            tally.git_entries += 1;
        }
        if meta.is_dir() {
            tally.directories += 1;
            let base_len = prefix.len();
            prefix.push('/');
            prefix.push_str(&name);
            walk(&entry.path(), prefix, tally, budget);
            prefix.truncate(base_len);
        } else {
            record(tally, budget, &name, Some(prefix.as_str()), &meta);
        }
    }
}

/// Add one entry that is not a folder, sizing a hard-linked file only once.
#[cfg(unix)]
fn record(
    tally: &mut Tally,
    budget: &mut Budget,
    name: &str,
    prefix: Option<&str>,
    meta: &fs::Metadata,
) {
    if budget.first_name_of(meta) {
        tally.record_leaf(name, prefix, leaf(meta));
    } else {
        tally.record_another_name(name);
    }
}

/// Where the standard library does not identify files, every name counts.
#[cfg(not(unix))]
fn record(
    tally: &mut Tally,
    _budget: &mut Budget,
    name: &str,
    prefix: Option<&str>,
    meta: &fs::Metadata,
) {
    tally.record_leaf(name, prefix, leaf(meta));
}
