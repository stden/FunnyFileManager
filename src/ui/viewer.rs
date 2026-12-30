//! Far's F3 viewer: a status line on row 0, the file on every row below.
//!
//! Full screen and borderless, as the editor is. The old centred box with a
//! title cost the file ten columns and two rows to draw a frame around what
//! is, in Far, the whole screen — and the frame's title said less than the
//! status line does.

use std::path::Path;

use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Clear, Paragraph},
    Frame,
};

use super::code::highlighted_window;
use super::{fit_name, head_cells, palette, tail_cells, Cells, FAR_BLUE};
use crate::models::{ImageState, ViewSource, ViewedFile, Viewer, ViewerMode};

mod image;

/// Rows the viewer spends on chrome: its status line, and nothing else.
const VIEWER_BAR_HEIGHT: u16 = 1;

pub(super) fn render_viewer(f: &mut Frame<'_>, viewer: &Viewer) {
    let area = f.area();
    let body = Rect {
        y: area.y.saturating_add(VIEWER_BAR_HEIGHT),
        height: area.height.saturating_sub(VIEWER_BAR_HEIGHT),
        ..area
    };
    // Keys page from `App.viewport`, recorded at dispatch time. Drawing uses
    // this frame's height so a test that only renders still fills the body,
    // and a resize is visible on the next frame without the renderer writing
    // back into the model.
    let page = usize::from(body.height);

    f.render_widget(Clear, area);
    render_viewer_bar(
        f,
        viewer,
        Rect {
            height: VIEWER_BAR_HEIGHT.min(area.height),
            ..area
        },
        page,
    );

    render_viewer_body(f, viewer, body);
}

fn render_viewer_body(f: &mut Frame<'_>, viewer: &Viewer, body: Rect) {
    if let Some(image) = &viewer.image {
        image::render(f, viewer, image, body);
        return;
    }
    let page = usize::from(body.height);
    // Reports and hex dumps are unhighlighted; syntax highlighting applies only to text files.
    let path = match (&viewer.source, viewer.mode) {
        (ViewSource::File(file), ViewerMode::Text) => file.path.as_path(),
        _ => Path::new(""),
    };
    let local_top = viewer.scroll.lines().saturating_sub(viewer.window_start());
    let lines = highlighted_window(
        &viewer.highlights,
        path,
        &viewer.lines,
        local_top,
        page,
        Cells::new(viewer.col.cells()),
        Cells::columns(body.width),
    );
    f.render_widget(
        Paragraph::new(lines).style(Style::default().fg(palette::CODE_NORMAL).bg(FAR_BLUE)),
        body,
    );
}

/// The status line: the path on the left, Far's fields flush right.
fn render_viewer_bar(f: &mut Frame<'_>, viewer: &Viewer, area: Rect, page: usize) {
    let row = bar_row(
        viewer,
        Cells::columns(area.width),
        &crate::clock::now(),
        page,
    );
    f.render_widget(
        Paragraph::new(Line::from(Span::raw(row))).style(
            Style::default()
                .bg(palette::STATUS_BAR_BG)
                .fg(palette::STATUS_BAR_FG),
        ),
        area,
    );
}

/// The status line's text, exactly `width` cells of it.
///
/// A pure function of the viewer and the clock so the tests can pin the row
/// to the character; `crate::clock::now()` would drift under them.
///
/// The path gives way first, cut from its head as Far cuts it — the file name
/// at its tail is what says which file this is; a report's title keeps its
/// head. When even the fields do not fit, the row is cut as a whole rather
/// than wrapped.
fn bar_row(viewer: &Viewer, width: Cells, clock: &str, page: usize) -> String {
    let (left, right) = match &viewer.source {
        ViewSource::File(file) => {
            let right = file_fields(viewer, file, clock, page);
            let shown = viewer.gallery.as_ref().map(|gallery| gallery.current().0);
            let raw = crate::path_display::label(shown.unwrap_or(&file.path));
            let path = crate::ui::printable_name(&raw);
            (
                tail_cells(&path, width.saturating_sub(Cells::of(&right))),
                right,
            )
        }
        ViewSource::Report(title) => {
            let right = format!("│{clock}");
            let title = crate::ui::printable_name(title);
            (
                head_cells(&title, width.saturating_sub(Cells::of(&right))),
                right,
            )
        }
    };
    let gap = " ".repeat(
        width
            .saturating_sub(Cells::of(&left) + Cells::of(&right))
            .get(),
    );
    fit_name(&format!("{left}{gap}{right}"), width)
}

/// The fields of an image, or of the gallery over it.
fn image_fields(viewer: &Viewer, clock: &str) -> Option<String> {
    if let Some(gallery) = &viewer.gallery {
        let (_, number, count) = gallery.current();
        return Some(format!("│Gallery│{number}/{count}│{clock}"));
    }
    Some(match viewer.image.as_ref()? {
        ImageState::Ready(image) => format!(
            "│{}│{}×{}│{} bytes│{}x│{clock}",
            image.format(),
            image.width(),
            image.height(),
            image.size(),
            viewer.image_zoom
        ),
        ImageState::Pending | ImageState::Loading(_) => format!("│Loading image…│{clock}"),
        ImageState::Failed(_) => format!("│Image unavailable│{clock}"),
    })
}

/// Far's fields for a file, flush right on the status line.
fn file_fields(viewer: &Viewer, file: &ViewedFile, clock: &str, page: usize) -> String {
    if let Some(fields) = image_fields(viewer, clock) {
        return fields;
    }
    let mode = match viewer.mode {
        ViewerMode::Text => "t",
        ViewerMode::Hex => "h",
    };
    let percent = format!(
        "{}%",
        super::scroll_percent(viewer.scroll.lines(), page, viewer.total_lines())
    );
    format!(
        "│{mode}│{:<5}│{:<8}│Col {:<4}│{percent:<5}│{clock}",
        file.encoding.label(),
        file.size.bytes(),
        viewer.col.cells(),
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_body;
#[cfg(test)]
mod tests_image;
