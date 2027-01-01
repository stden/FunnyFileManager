//! Purpose: Load the gallery's thumbnails, a few at a time, small already when
//! they leave their worker.

use std::path::PathBuf;
use std::sync::{mpsc, Arc};

use super::{spawn_decoder, Decoder, Redraw};
use crate::image_render::sheet;
use crate::models::{App, DecodedImage, Gallery, ImageState, Overlay};

/// Whole pictures decoded at once; each may take 64 MiB before it is reduced.
const AT_ONCE: usize = 4;

#[derive(Default)]
pub(super) struct Thumbnails {
    running: Vec<Running>,
    next_id: u64,
}

struct Running {
    id: u64,
    path: PathBuf,
    receiver: mpsc::Receiver<Result<DecodedImage, String>>,
}

fn gallery(app: &mut App) -> Option<&mut Gallery> {
    match &mut app.overlay {
        Overlay::Viewer(viewer) => viewer.gallery.as_mut(),
        _ => None,
    }
}

impl Thumbnails {
    pub(super) fn pump(&mut self, app: &mut App, decoder: &Arc<Decoder>) -> Redraw {
        let mut gallery = gallery(app);
        let mut redraw = Redraw::Unchanged;
        self.running.retain(|job| {
            let result = match job.receiver.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return true,
                Err(mpsc::TryRecvError::Disconnected) => Err("Image worker stopped".to_owned()),
                Ok(result) => result,
            };
            let state = gallery
                .as_mut()
                .and_then(|open| open.thumbnail_mut(&job.path));
            if let Some(state) = state.filter(|state| **state == ImageState::Loading(job.id)) {
                *state = result.map_or_else(ImageState::Failed, ImageState::Ready);
                redraw = Redraw::Needed;
            }
            false
        });
        let Some(gallery) = gallery else {
            return redraw;
        };
        while self.running.len() < AT_ONCE {
            let Some((path, state)) = gallery.next_request() else {
                break;
            };
            *state = self.start(path, decoder);
            redraw = Redraw::Needed;
        }
        redraw
    }

    fn start(&mut self, path: PathBuf, decoder: &Arc<Decoder>) -> ImageState {
        self.next_id = self.next_id.wrapping_add(1);
        let id = self.next_id;
        let decoder = Arc::clone(decoder);
        let small: Arc<Decoder> =
            Arc::new(move |path| decoder(path).map(|image| sheet::thumbnail(&image)));
        let (sender, receiver) = mpsc::channel();
        if spawn_decoder(path.clone(), small, sender).is_err() {
            return ImageState::Failed("Cannot start image worker".to_owned());
        }
        self.running.push(Running { id, path, receiver });
        ImageState::Loading(id)
    }

    #[cfg(test)]
    pub(super) fn is_busy(&self) -> bool {
        !self.running.is_empty()
    }

    /// Leave the first tile to a worker that went away without an answer.
    #[cfg(test)]
    pub(super) fn stopped_for_test(&mut self, app: &mut App) {
        let (path, state) = gallery(app).unwrap().next_request().unwrap();
        *state = ImageState::Loading(0);
        let (_, receiver) = mpsc::channel();
        self.running.push(Running {
            id: 0,
            path,
            receiver,
        });
    }
}
