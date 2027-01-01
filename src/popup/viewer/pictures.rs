//! Purpose: Keys that go from one picture of the folder to another: the arrows
//! of the image viewer and its gallery.

use crossterm::event::KeyCode;

use crate::models::{App, GalleryMove, Overlay};
use crate::ops::viewer::image;

/// Whether `code` moved between pictures, or belongs to the open gallery.
pub(super) fn key(app: &mut App, code: KeyCode) -> bool {
    let Overlay::Viewer(viewer) = &app.overlay else {
        return false;
    };
    if viewer.image.is_none() {
        return false;
    }
    if viewer.gallery.is_some() {
        return gallery_key(app, code);
    }
    // A magnified picture is moved by the arrows; a whole one has nowhere to go.
    let whole = viewer.image_zoom <= 1;
    match code {
        KeyCode::Left | KeyCode::Up if whole => image::step(app, false),
        KeyCode::Right | KeyCode::Down if whole => image::step(app, true),
        KeyCode::PageUp => image::step(app, false),
        KeyCode::PageDown => image::step(app, true),
        KeyCode::Enter => return image::open_gallery(app),
        _ => return false,
    }
    true
}

/// Function keys are left to the viewer, which closes on F3 and F10.
fn gallery_key(app: &mut App, code: KeyCode) -> bool {
    let Overlay::Viewer(viewer) = &mut app.overlay else {
        return false;
    };
    if code == KeyCode::Esc {
        viewer.gallery = None;
    }
    let Some(gallery) = &mut viewer.gallery else {
        return true;
    };
    let to = match code {
        KeyCode::Left => GalleryMove::Left,
        KeyCode::Right => GalleryMove::Right,
        KeyCode::Up => GalleryMove::Up,
        KeyCode::Down => GalleryMove::Down,
        KeyCode::PageUp => GalleryMove::PageUp,
        KeyCode::PageDown => GalleryMove::PageDown,
        KeyCode::Home => GalleryMove::First,
        KeyCode::End => GalleryMove::Last,
        KeyCode::Enter => {
            let path = gallery.current().0.to_path_buf();
            image::show(app, &path);
            return true;
        }
        KeyCode::F(_) => return false,
        _ => return true,
    };
    gallery.go(to);
    true
}

#[cfg(test)]
mod tests;
