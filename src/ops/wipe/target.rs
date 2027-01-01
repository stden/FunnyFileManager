//! Purpose: Open for zero-filling exactly the file that was checked, never
//! whatever a link or another process has put at its name since.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;

/// `O_NOFOLLOW` refuses a link, `O_NONBLOCK` keeps a FIFO from stalling the
/// open, and the device and inode must still be the ones `checked` saw.
#[cfg(unix)]
pub(super) fn open_checked(path: &Path, checked: &fs::Metadata) -> io::Result<File> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

    let flags = i32::try_from((rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits())
        .map_err(io::Error::other)?;
    let file = OpenOptions::new()
        .write(true)
        .custom_flags(flags)
        .open(path)?;
    let opened = file.metadata()?;
    if !opened.is_file() || (opened.dev(), opened.ino()) != (checked.dev(), checked.ino()) {
        return Err(io::Error::other(
            "The file was replaced while being wiped; nothing was written",
        ));
    }
    Ok(file)
}

#[cfg(not(unix))]
pub(super) fn open_checked(path: &Path, _checked: &fs::Metadata) -> io::Result<File> {
    crate::fileload::open_regular(path, OpenOptions::new().write(true))
}
