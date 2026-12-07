//! Purpose: Finds the leftover paths under a project root and removes one of them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const TARGET_DIR_NAME: &str = "target";
const CACHE_DIR_NAMES: [&str; 3] = ["__pycache__", ".pytest_cache", ".ruff_cache"];
const PROFILE_SUFFIX: &str = ".profraw";
/// Never entered by the walk. `target/` is added whole by `--target`, not walked.
const SKIPPED_DIR_NAMES: [&str; 2] = [".git", TARGET_DIR_NAME];

/// Returns the sorted leftover paths under `root`. `target/` joins them only when asked.
pub(super) fn find(root: &Path, include_target: bool) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let target = root.join(TARGET_DIR_NAME);
    if include_target && fs::symlink_metadata(&target).is_ok() {
        found.push(target);
    }
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let file_type = entry.file_type()?;
            if is_leftover(&name, file_type) {
                found.push(entry.path());
            } else if file_type.is_dir() && !SKIPPED_DIR_NAMES.contains(&name.as_str()) {
                pending.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

/// A cache directory (or a symlink named like one), or a coverage profile that is not a directory.
fn is_leftover(name: &str, file_type: fs::FileType) -> bool {
    let is_cache =
        CACHE_DIR_NAMES.contains(&name) && (file_type.is_dir() || file_type.is_symlink());
    let is_profile = name.ends_with(PROFILE_SUFFIX) && !file_type.is_dir();
    is_cache || is_profile
}

/// Deletes a leftover. A symlink is unlinked, so the tree it points to is kept.
pub(super) fn remove(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}
