//! Purpose: Backing store for `Viewer`: in-memory bytes or windowed large file.

use std::fmt;
use std::io;
use std::sync::{Arc, Mutex};

use super::hex::BYTES_PER_ROW;
use super::types::{LineNumber, LineWindow, TabExpansion, TabWidth};
use super::window::WindowedFile;
use super::ViewerMode;
use crate::encoding::TextEncoding;

mod memory;

pub(super) const WINDOW_MARGIN: usize = 64;
pub(super) const INITIAL_HEX_WINDOW: usize = 256;

#[derive(Clone)]
pub(super) struct WindowedState {
    reader: Arc<Mutex<WindowedFile>>,
    tabs: TabWidth,
    pub(super) window_start: LineNumber,
    pub(super) total_lines: usize,
}

impl fmt::Debug for WindowedState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WindowedState(<file>)")
    }
}

impl WindowedState {
    pub(super) fn new(
        reader: WindowedFile,
        tabs: TabWidth,
        mode: ViewerMode,
        encoding: TextEncoding,
        initial_page: usize,
    ) -> io::Result<(Self, Vec<String>)> {
        let mut reader = reader;
        let total_lines = reader.total_lines(mode);
        let count = initial_page.saturating_add(WINDOW_MARGIN * 2);
        let lines = reader.read_window(
            LineWindow::new(LineNumber::ZERO, count),
            mode,
            encoding,
            tabs,
        )?;
        let state = Self {
            reader: Arc::new(Mutex::new(reader)),
            tabs,
            window_start: LineNumber::ZERO,
            total_lines,
        };
        Ok((state, lines))
    }

    pub(super) fn reload_around(
        &mut self,
        top: LineNumber,
        page: usize,
        mode: ViewerMode,
        encoding: TextEncoding,
    ) -> Vec<String> {
        let Ok(mut guard) = self.reader.lock() else {
            return Vec::new();
        };
        self.total_lines = guard.total_lines(mode);
        let start = top.saturating_sub(WINDOW_MARGIN);
        let count = page.saturating_add(WINDOW_MARGIN * 2);
        self.window_start = start;
        guard
            .read_window(LineWindow::new(start, count), mode, encoding, self.tabs)
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default)]
pub(super) enum Backing {
    #[default]
    Report,
    Memory {
        bytes: Arc<[u8]>,
        tab_expansion: TabExpansion,
        hex_window_start: LineNumber,
    },
    Windowed(Box<WindowedState>),
}

impl Backing {
    pub(super) const fn window_start(&self, mode: ViewerMode) -> LineNumber {
        match (self, mode) {
            (Self::Windowed(state), _) => state.window_start,
            (
                Self::Memory {
                    hex_window_start, ..
                },
                ViewerMode::Hex,
            ) => *hex_window_start,
            (Self::Report, ViewerMode::Hex)
            | (Self::Report | Self::Memory { .. }, ViewerMode::Text) => LineNumber::ZERO,
        }
    }

    pub(super) fn total_lines(&self, mode: ViewerMode, in_memory_len: usize) -> usize {
        match (self, mode) {
            (Self::Windowed(state), _) => state.total_lines,
            (Self::Memory { bytes, .. }, ViewerMode::Hex) => {
                bytes.len().div_ceil(BYTES_PER_ROW).max(1)
            }
            (Self::Report, ViewerMode::Hex)
            | (Self::Report | Self::Memory { .. }, ViewerMode::Text) => in_memory_len,
        }
    }

    /// Reloads the visible lines only when the requested page is not loaded yet.
    pub(super) fn sync_window(
        &mut self,
        lines: &mut Vec<String>,
        top: usize,
        page: usize,
        mode: ViewerMode,
        encoding: TextEncoding,
    ) {
        if !self.covers(lines.len(), top, page, mode) {
            self.rebuild(lines, top, page, mode, encoding);
        }
    }

    fn covers(&self, loaded: usize, top: usize, page: usize, mode: ViewerMode) -> bool {
        let start = self.window_start(mode);
        let end = top.saturating_add(page).min(self.total_lines(mode, loaded));
        top >= start.get() && end <= start.saturating_add(loaded).get()
    }

    pub(super) fn rebuild(
        &mut self,
        lines: &mut Vec<String>,
        top: usize,
        page: usize,
        mode: ViewerMode,
        encoding: TextEncoding,
    ) {
        match self {
            Self::Report => {}
            Self::Memory {
                bytes,
                tab_expansion,
                hex_window_start,
            } => {
                *lines = memory::rebuild_memory(
                    bytes,
                    *tab_expansion,
                    hex_window_start,
                    LineNumber::new(top),
                    page,
                    mode,
                    encoding,
                );
            }
            Self::Windowed(state) => {
                *lines = state.reload_around(LineNumber::new(top), page, mode, encoding);
            }
        }
    }
}

pub(super) const fn next_encoding(current: TextEncoding) -> TextEncoding {
    match current {
        TextEncoding::Utf8 => TextEncoding::Utf8Bom,
        TextEncoding::Utf8Bom => TextEncoding::Utf16Le,
        TextEncoding::Utf16Le => TextEncoding::Utf16Be,
        TextEncoding::Utf16Be => TextEncoding::Windows1251,
        TextEncoding::Windows1251 => TextEncoding::Oem866,
        TextEncoding::Oem866 => TextEncoding::Windows1252,
        TextEncoding::Windows1252 => TextEncoding::Utf8,
    }
}

#[cfg(test)]
mod tests;
