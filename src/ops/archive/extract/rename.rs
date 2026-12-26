//! Purpose: Publish archive entries with a no-replacement rename where supported.

use std::{io, path::Path};

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn exclusive(source: &Path, destination: &Path) -> io::Result<()> {
    use rustix::fs::{renameat_with, RenameFlags, CWD};

    renameat_with(CWD, source, CWD, destination, RenameFlags::NOREPLACE).map_err(rename_error)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn rename_error(error: rustix::io::Errno) -> io::Error {
    use rustix::io::Errno;

    // Older kernels and some mounted filesystems do not support the flag.
    if matches!(error, Errno::INVAL | Errno::NOSYS | Errno::NOTSUP) || error == Errno::OPNOTSUPP {
        return io::ErrorKind::Unsupported.into();
    }
    error.into()
}

#[cfg(test)]
mod tests;

#[cfg(windows)]
pub(super) fn exclusive(source: &Path, destination: &Path) -> io::Result<()> {
    crate::platform::rename_no_replace(source, destination)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub(super) fn exclusive(_source: &Path, _destination: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
