//! Single-entry copy helper for `batch_copy` respecting the `recursive` flag.

use super::ensure_not_self_copy;
use crate::fsops::copy_entry_into;
use crate::naming::{entry_name, join_child};
use crate::FfmServer;
use std::path::Path;

pub(super) fn copy_batch_entry(
    server: &FfmServer,
    dest: &Path,
    src_path: &str,
    recursive: bool,
) -> Result<String, String> {
    let source = server.safe_path_nofollow_entry(src_path)?;
    let name = entry_name(&source);
    let target = join_child(dest, &name)?;
    ensure_not_self_copy(&source, &target)?;
    copy_entry_into(&source, dest, &target, recursive)?;
    Ok(name)
}
