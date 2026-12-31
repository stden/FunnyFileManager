//! Windows Terminal loads this per-user fragment when opening the dedicated FFM profile.
use crate::file_write::{create_dirs_owner_only, replace_owner_only, SyncPolicy};
use serde_json::{json, Value};
use std::{
    io,
    path::{Path, PathBuf},
};

const GUID: &str = "{ae00283a-2dbb-5ffe-a759-4deb9a3046e0}";
const NAME: &str = "FunnyFileManager";

#[derive(Clone)]
pub struct Profile {
    path: PathBuf,
    command: String,
}

impl Profile {
    #[cfg(windows)]
    pub(crate) fn current() -> io::Result<Self> {
        let local = std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| io::Error::other("LOCALAPPDATA unavailable"))?;
        Self::new(Path::new(&local), &std::env::current_exe()?)
    }

    fn new(local: &Path, exe: &Path) -> io::Result<Self> {
        if !local.is_absolute() || !exe.is_absolute() {
            return Err(io::Error::other("Expected absolute profile paths"));
        }
        let exe = exe
            .to_str()
            .ok_or_else(|| io::Error::other("Invalid executable path"))?;
        Ok(Self {
            path: local.join("Microsoft/Windows Terminal/Fragments/FunnyFileManager/profile.json"),
            command: format!("\"{exe}\""),
        })
    }

    /// Explicit installation may move the launcher to a newer executable.
    pub(crate) fn install(&self, size: Option<u16>) -> io::Result<()> {
        self.write(size, true)
    }

    /// Saving a size from a different build must not retarget an existing launcher.
    pub(super) fn update(&self, size: Option<u16>) -> io::Result<()> {
        self.write(size, false)
    }

    fn write(&self, size: Option<u16>, install: bool) -> io::Result<()> {
        let mut document = self.read()?;
        let entry = document
            .get_mut("profiles")
            .and_then(Value::as_array_mut)
            .and_then(|profiles| {
                profiles
                    .iter_mut()
                    .find(|p| p.get("guid").and_then(Value::as_str) == Some(GUID))
            })
            .ok_or_else(|| io::Error::other("Unrecognized Windows Terminal profile"))?;
        if install {
            entry["commandline"] = json!(self.command);
        }
        set_size(entry, size)?;
        let text = serde_json::to_string_pretty(&document).map_err(io::Error::other)?;
        let dir = self.path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        create_dirs_owner_only(dir)?;
        replace_owner_only(
            &self.path,
            "FFM terminal profile",
            &text,
            SyncPolicy::Always,
        )
    }

    fn read(&self) -> io::Result<Value> {
        match self.path.symlink_metadata() {
            Ok(meta) if !meta.is_file() => Err(io::Error::other("Expected a regular profile file")),
            Ok(_) => {
                let body = crate::fileload::read_small_file(&self.path, "FFM terminal profile")?;
                serde_json::from_str(&body).map_err(io::Error::other)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(json!({
                "profiles": [{"guid": GUID, "name": NAME, "commandline": self.command}]
            })),
            Err(error) => Err(error),
        }
    }
}

fn set_size(entry: &mut Value, size: Option<u16>) -> io::Result<()> {
    if let Some(points) = size {
        let object = entry.as_object_mut().ok_or(io::ErrorKind::InvalidData)?;
        let font = object.entry("font").or_insert_with(|| json!({}));
        font.as_object_mut()
            .ok_or_else(|| io::Error::other("Invalid Windows Terminal font settings"))?
            .insert("size".into(), json!(points));
    } else if let Some(font) = entry.get_mut("font").and_then(Value::as_object_mut) {
        font.remove("size");
    }
    Ok(())
}

#[cfg(test)]
mod tests;
