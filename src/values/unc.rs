//! Purpose: Recognise UNC / network paths without touching the filesystem.

use std::path::{Component, Path, Prefix};

/// Whether `path` points to a network/UNC share (`\\server\share` or
/// `\\?\UNC\...`). Local verbatim paths (`\\?\C:\...`) return `false`.
#[must_use]
pub fn is_unc_path(path: &Path) -> bool {
    if matches!(
        path.components().next(),
        Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
    ) {
        return true;
    }
    let raw = path.to_string_lossy();
    raw.starts_with(r"\\?\UNC\")
        || (raw.starts_with(r"\\") && !raw.starts_with(r"\\?\") && !raw.starts_with(r"\\.\"))
        || raw.starts_with("//")
}
