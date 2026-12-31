//! Shell quoting for file paths used by menu command templates.

use std::{io, path::Path};

/// Inside single quotes `sh` reads every byte as itself, line breaks included.
#[cfg(unix)]
pub(super) fn quote(path: &Path) -> io::Result<String> {
    Ok(format!("'{}'", text(path)?.replace('\'', "'\\''")))
}

#[cfg(windows)]
pub(super) fn quote(path: &Path) -> io::Result<String> {
    Ok(format!("\"{}\"", text(path)?.replace('"', "\"\"")))
}

/// A command line is text, so a name that is not Unicode is refused: spelled
/// with replacement characters it would name some other file.
fn text(path: &Path) -> io::Result<&str> {
    path.to_str().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "The file name is not valid Unicode and cannot be put into a command",
        )
    })
}

#[cfg(test)]
mod tests;
