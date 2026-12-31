//! Start image viewing from the panel's already known entry type.

use std::path::{Path, PathBuf};

use crate::models::{App, Gallery, Overlay, Viewer};
use crate::status::Status;

/// Avoid another filesystem stat for a selected image: the current listing
/// already distinguishes files from directories and links to directories.
pub(super) fn selected(app: &App) -> Option<PathBuf> {
    let panel = app.get_active_panel_ref();
    if panel.get_selected_entry()?.kind.is_dir() {
        return None;
    }
    panel
        .selected_path()
        .filter(|path| crate::images::is_supported_path(path))
}

pub(super) fn open(app: &mut App, selected: PathBuf) {
    app.set_status(Status::Viewing(selected.display().to_string()));
    app.view_history.touch(&selected);
    app.set_overlay(Overlay::Viewer(Viewer::image(selected)));
}

/// The pictures of the active panel, in the order it lists them.
fn listed(app: &App) -> Vec<PathBuf> {
    let panel = app.get_active_panel_ref();
    let pictures = panel.entries.iter().filter(|entry| !entry.kind.is_dir());
    pictures
        .map(|entry| panel.path.join(entry.disk_name()))
        .filter(|path| crate::images::is_supported_path(path))
        .collect()
}

fn viewed(app: &App) -> Option<PathBuf> {
    let Overlay::Viewer(viewer) = &app.overlay else {
        return None;
    };
    viewer.viewed_file().map(|file| file.path.clone())
}

/// Show the picture after (`forward`) or before the one on screen. The first
/// and the last stay, and so does a picture the active panel does not list.
pub fn step(app: &mut App, forward: bool) {
    let pictures = listed(app);
    let Some(current) = viewed(app) else {
        return;
    };
    let next = pictures
        .iter()
        .position(|path| *path == current)
        .and_then(|at| at.checked_add_signed(if forward { 1 } else { -1 }))
        .and_then(|at| pictures.get(at));
    if let Some(next) = next {
        show(app, next);
    }
}

/// The pictures around the one on screen: the next, then the previous.
pub fn neighbours(app: &App) -> Vec<PathBuf> {
    let pictures = listed(app);
    let current = viewed(app).and_then(|path| pictures.iter().position(|known| *known == path));
    let Some(at) = current else {
        return Vec::new();
    };
    [at.checked_add(1), at.checked_sub(1)]
        .into_iter()
        .flatten()
        .filter_map(|at| pictures.get(at).cloned())
        .collect()
}

/// Open the gallery of the panel's pictures over the viewer; `false` when the
/// panel does not list the picture on screen.
pub fn open_gallery(app: &mut App) -> bool {
    let gallery = viewed(app).and_then(|current| Gallery::new(listed(app), &current));
    let Overlay::Viewer(viewer) = &mut app.overlay else {
        return false;
    };
    viewer.gallery = gallery;
    viewer.gallery.is_some()
}

/// View `path` and leave the panel's cursor on it, so that closing the viewer
/// returns to the picture seen last.
pub fn show(app: &mut App, path: &Path) {
    let panel = app.get_active_panel();
    let row = panel
        .entries
        .iter()
        .position(|entry| panel.path.join(entry.disk_name()) == path);
    if row.is_some() {
        panel.select(row);
    }
    open(app, path.to_path_buf());
}
