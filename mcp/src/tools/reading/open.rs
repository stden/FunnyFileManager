//! Purpose: Open a path for reading without ever waiting on it.

use rmcp::ErrorData as McpError;
use std::{fs, io, path::Path};

/// Open for reading without waiting: a FIFO with no writer would otherwise hold
/// a runtime thread forever. On a regular file the flag changes nothing.
pub(super) fn open_without_blocking(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        let flags = rustix::fs::OFlags::NONBLOCK.bits();
        options.custom_flags(i32::try_from(flags).map_err(io::Error::other)?);
    }
    options.open(path)
}

pub(super) fn require_regular(meta: &fs::Metadata) -> Result<(), McpError> {
    if !meta.is_file() {
        return Err(McpError::invalid_params("not a regular file", None));
    }
    Ok(())
}
