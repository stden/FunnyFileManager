//! Purpose: Reads directory trees for size reporting and text rendering.

pub use gaps::Gaps;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

mod gaps;

/// Return the bytes held by a file or directory tree, counting each link as
/// the link itself instead of following its target.
///
/// Not following links prevents both observing data outside the MCP root and
/// recursing forever through a link to an ancestor.
#[must_use]
pub fn directory_size(path: &Path) -> u64 {
    directory_usage(path).0
}

/// [`directory_size`], with what the walk could not cover.
#[must_use]
pub fn directory_usage(path: &Path) -> (u64, Gaps) {
    directory_size_with_budget(path, TREE_WALK_BUDGET)
}

fn directory_size_with_budget(path: &Path, budget: usize) -> (u64, Gaps) {
    let mut gaps = Gaps::default();
    let Ok(metadata) = fs::symlink_metadata(path) else {
        gaps.skip();
        return (0, gaps);
    };
    if !metadata.is_dir() {
        return (metadata.len(), gaps);
    }

    let mut bytes = 0_u64;
    let mut visited = 0usize;
    let mut pending: Vec<PathBuf> = vec![path.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in gaps.listed(fs::read_dir(directory)) {
            if visited >= budget {
                gaps.truncated = true;
                return (bytes, gaps);
            }
            visited += 1;
            bytes += entry_size(&entry, &mut pending);
        }
    }
    (bytes, gaps)
}

/// Classify one entry without following links; unreadable metadata contributes no bytes.
fn entry_size(entry: &fs::DirEntry, pending: &mut Vec<PathBuf>) -> u64 {
    entry_size_for_type(entry, &entry.file_type(), pending)
}

fn entry_size_for_type(
    entry: &fs::DirEntry,
    file_type: &std::io::Result<fs::FileType>,
    pending: &mut Vec<PathBuf>,
) -> u64 {
    match file_type {
        Ok(file_type) if file_type.is_dir() && !file_type.is_symlink() => {
            pending.push(entry.path());
            0
        }
        // DirEntry metadata does not follow links and reuses enumeration data on Windows.
        Ok(_) => entry.metadata().map_or(0, |metadata| metadata.len()),
        // Keep best-effort support for filesystems that supply metadata but no type.
        Err(_) => {
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                return 0;
            };
            if metadata.is_dir() {
                pending.push(entry.path());
                0
            } else {
                metadata.len()
            }
        }
    }
}

/// Render `path` as a sorted, connector-prefixed directory tree. Symlinks are
/// rendered as leaf entries and are never traversed.
#[must_use]
pub fn render_directory_tree(path: &Path, max_depth: usize) -> String {
    render_directory_tree_with_gaps(path, max_depth).0
}

/// [`render_directory_tree`], with what the walk could not cover.
#[must_use]
pub fn render_directory_tree_with_gaps(path: &Path, max_depth: usize) -> (String, Gaps) {
    let max_depth = max_depth.min(64);
    let mut walk = TreeRender {
        max_depth,
        visited: 0,
        gaps: Gaps::default(),
        output: format!("{}/", path.display()),
    };
    walk.append(path, &mut String::new(), 0);
    (walk.output, walk.gaps)
}

struct TreeRender {
    max_depth: usize,
    visited: usize,
    gaps: Gaps,
    output: String,
}

struct TreeEntry {
    entry: fs::DirEntry,
    name: OsString,
    is_dir: bool,
}

fn sorted_entries(path: &Path, gaps: &mut Gaps) -> Vec<TreeEntry> {
    let mut entries = Vec::new();
    for entry in gaps.listed(fs::read_dir(path)) {
        entries.push(TreeEntry {
            name: entry.file_name(),
            is_dir: entry
                .file_type()
                .is_ok_and(|file_type| file_type.is_dir() && !file_type.is_symlink()),
            entry,
        });
    }
    // Names within one directory are unique, so stable ordering for equal keys
    // cannot affect the rendered result.
    entries.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    entries
}

const TREE_WALK_BUDGET: usize = 50_000;

impl TreeRender {
    fn append(&mut self, path: &Path, prefix: &mut String, depth: usize) {
        if depth >= self.max_depth {
            return;
        }
        let entries = sorted_entries(path, &mut self.gaps);
        let count = entries.len();
        for (index, tree_entry) in entries.into_iter().enumerate() {
            if self.visited >= TREE_WALK_BUDGET {
                self.gaps.truncated = true;
                return;
            }
            self.visited += 1;
            let is_last = index == count - 1;
            append_entry_line(prefix, is_last, &tree_entry, &mut self.output);
            if tree_entry.is_dir {
                let prev_len = prefix.len();
                prefix.push_str(indent(is_last));
                self.append(&tree_entry.entry.path(), prefix, depth + 1);
                prefix.truncate(prev_len);
            }
        }
    }
}

const fn indent(is_last: bool) -> &'static str {
    if is_last {
        "    "
    } else {
        "│   "
    }
}

fn append_entry_line(prefix: &str, is_last: bool, entry: &TreeEntry, output: &mut String) {
    let connector = if is_last { "└── " } else { "├── " };
    let name = entry.name.to_string_lossy();
    output.reserve(1 + prefix.len() + connector.len() + name.len() + usize::from(entry.is_dir));
    output.push('\n');
    output.push_str(prefix);
    output.push_str(connector);
    output.push_str(&name);
    if entry.is_dir {
        output.push('/');
    }
}

#[cfg(test)]
mod tests;
