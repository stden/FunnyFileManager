//! Purpose: Decode the neighbours of the picture on screen before they are
//! asked for, and remember the pictures decoded last.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::SystemTime;

use super::Decoder;
use crate::models::{App, DecodedImage, ImageState, Overlay};

/// Bytes of pixels remembered: three pictures of twelve megapixels.
const REMEMBERED: usize = 160 * 1024 * 1024;

/// What tells one version of a file from the next.
type Stamp = (u64, Option<SystemTime>);
type Memory = Arc<Mutex<VecDeque<(PathBuf, Stamp, DecodedImage)>>>;

#[derive(Default)]
pub(super) struct Ahead {
    memory: Memory,
    /// The picture whose neighbours were read last, and the thread reading them.
    around: Option<PathBuf>,
    reader: Option<JoinHandle<()>>,
}

impl Ahead {
    /// Decode through the memory: a picture read ahead comes back at once.
    pub(super) fn decoder(&self) -> Arc<Decoder> {
        let memory = Arc::clone(&self.memory);
        Arc::new(move |path| remembered(&memory, path, crate::images::decode))
    }

    pub(super) fn forget(&self) {
        self.memory
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// Start on the neighbours once the picture itself is on screen, one
    /// thread at a time, so that quick browsing does not pile up work.
    pub(super) fn pump(&mut self, app: &App) {
        let Some(shown) = shown(app).filter(|path| self.around.as_deref() != Some(*path)) else {
            return;
        };
        if self
            .reader
            .as_ref()
            .is_some_and(|reader| !reader.is_finished())
        {
            return;
        }
        self.around = Some(shown.to_path_buf());
        let neighbours = crate::ops::viewer::image::neighbours(app);
        let decoder = self.decoder();
        let read = move || {
            for path in neighbours {
                drop(decoder(&path));
            }
        };
        let thread = std::thread::Builder::new().name("ffm-image-ahead".to_owned());
        // Without the thread the neighbours are simply read when asked for.
        self.reader = thread.spawn(read).ok();
    }
}

fn shown(app: &App) -> Option<&Path> {
    let Overlay::Viewer(viewer) = &app.overlay else {
        return None;
    };
    let ready = matches!(viewer.image, Some(ImageState::Ready(_))) && viewer.gallery.is_none();
    viewer
        .viewed_file()
        .filter(|_| ready)
        .map(|file| file.path.as_path())
}

fn remembered(
    memory: &Memory,
    path: &Path,
    decode: fn(&Path) -> Result<DecodedImage, String>,
) -> Result<DecodedImage, String> {
    let stamp =
        std::fs::metadata(path).map_or((0, None), |meta| (meta.len(), meta.modified().ok()));
    let known = memory
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|(known, at, _)| known == path && *at == stamp)
        .map(|(_, _, image)| image.clone());
    if let Some(image) = known {
        return Ok(image);
    }
    let image = decode(path)?;
    let mut memory = memory.lock().unwrap_or_else(PoisonError::into_inner);
    memory.retain(|(known, _, _)| known != path);
    memory.push_front((path.to_path_buf(), stamp, image.clone()));
    let mut total = 0;
    memory.retain(|(_, _, image)| {
        total += image.pixels.len();
        total <= REMEMBERED
    });
    drop(memory);
    Ok(image)
}

#[cfg(test)]
mod tests;
