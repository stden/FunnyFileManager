//! Purpose: What the live terminal tells about drawing images: the protocol
//! forced by `FFM_IMAGE_PROTOCOL`, the detected one, and the cell size.

use crossterm::terminal::WindowSize;

use crate::image_render::{detect, Choice, Mode};

/// The size of a terminal cell in pixels, when the terminal reports it.
pub(super) type CellProbe = fn() -> Option<(u16, u16)>;

#[derive(Clone, Copy)]
pub(super) struct Display {
    forced: Option<Choice>,
    detected: Mode,
    pub(super) cell: CellProbe,
}

impl Display {
    pub(super) fn from_environment(env: impl Fn(&str) -> Option<String>, cell: CellProbe) -> Self {
        let forced = env("FFM_IMAGE_PROTOCOL")
            .filter(|value| !value.is_empty())
            .map(|value| Choice::parse(&value).unwrap_or(Choice::Halfblocks));
        Self {
            forced,
            detected: detect(env),
            cell,
        }
    }

    /// The protocol for the `preference` of the settings. A sixel image is
    /// measured in pixels, so sixel is only picked automatically when the
    /// cell size is known.
    pub(super) fn mode(&self, preference: Choice) -> Mode {
        let detected = if self.detected == Mode::Sixel && (self.cell)().is_none() {
            Mode::Halfblocks
        } else {
            self.detected
        };
        self.forced.unwrap_or(preference).mode(detected)
    }
}

pub(super) fn window_cell() -> Option<(u16, u16)> {
    window_cell_from(crossterm::terminal::window_size)
}

pub(super) fn window_cell_from(probe: fn() -> std::io::Result<WindowSize>) -> Option<(u16, u16)> {
    let window = probe().ok()?;
    cell_of(&window)
}

/// Terminals that do not report pixels leave them zero.
pub(super) fn cell_of(window: &WindowSize) -> Option<(u16, u16)> {
    let width = window.width.checked_div(window.columns)?;
    let height = window.height.checked_div(window.rows)?;
    (width > 0 && height > 0).then_some((width, height))
}
