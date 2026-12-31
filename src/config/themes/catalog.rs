//! Purpose: The themes a user can choose: the built-in ones and the files of
//! the `themes` folder.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::{builtin, file::parse_theme, Palette};
use crate::fileload::{read_regular, Loaded};

pub const MAX_THEMES: usize = 64;
const MAX_FILE_BYTES: u64 = 16 * 1024;
const MAX_ENTRIES: usize = 1024;

/// The user's themes, in the order of their file names.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    themes: Vec<(String, Palette)>,
}

impl Catalog {
    /// The themes of `dir` and one line for each thing that could not be
    /// loaded. A missing folder holds no themes.
    #[must_use]
    pub fn load(dir: &Path) -> (Self, Vec<String>) {
        let mut catalog = Self::default();
        let mut files = match theme_files(dir) {
            Ok(files) => files,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return (catalog, Vec::new()),
            Err(error) => return (catalog, vec![format!("themes: {error}")]),
        };
        let mut problems = Vec::new();
        if files.len() > MAX_THEMES {
            files.truncate(MAX_THEMES);
            problems.push(format!("only the first {MAX_THEMES} theme files are read"));
        }
        for path in files {
            if let Err(error) = catalog.add(&path) {
                let name = path.file_name().map_or(path.as_path(), Path::new);
                problems.push(format!("{}: {error}", crate::path_display::label(name)));
            }
        }
        (catalog, problems)
    }

    fn add(&mut self, path: &Path) -> Result<(), String> {
        let (name, palette) = parse_theme(&read(path)?)?;
        if self.names().any(|taken| taken == name) {
            return Err(format!("name: {name:?} is already taken"));
        }
        self.themes.push((name, palette));
        Ok(())
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.themes.iter().map(|(name, _)| name.as_str())
    }

    /// The user's or the built-in theme called `name`.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<Palette> {
        self.themes
            .iter()
            .find(|(found, _)| found == name)
            .map(|(_, palette)| *palette)
            .or_else(|| builtin(name))
    }
}

fn theme_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = fs::read_dir(dir)?
        .take(MAX_ENTRIES)
        .flatten()
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    files.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "yaml" || extension == "yml")
    });
    files.sort();
    Ok(files)
}

fn read(path: &Path) -> Result<String, String> {
    match read_regular(path, MAX_FILE_BYTES).map_err(|error| error.to_string())? {
        Loaded::Bytes(bytes) => {
            String::from_utf8(bytes).map_err(|error| format!("not UTF-8 text ({error})"))
        }
        Loaded::NotRegular => Err("not a regular file".to_owned()),
        Loaded::TooLarge(_) => Err(format!("larger than {} KiB", MAX_FILE_BYTES / 1024)),
    }
}

#[cfg(test)]
mod tests;
