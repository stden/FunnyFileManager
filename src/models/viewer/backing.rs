//! Purpose: Backing store for `Viewer`: in-memory bytes or windowed large file.

use std::fmt;
use std::io;
use std::sync::{Arc, Mutex};

use super::hex::{decode_text_lines, format_hex_lines};
use super::window::WindowedFile;
use super::ViewerMode;
use crate::encoding::TextEncoding;

pub(super) const WINDOW_MARGIN: usize = 64;

#[derive(Clone)]
pub(super) struct WindowedState {
    reader: Arc<Mutex<WindowedFile>>,
    tab_size: usize,
    pub(super) window_start: usize,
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
        tab_size: usize,
        mode: ViewerMode,
        encoding: TextEncoding,
        initial_page: usize,
    ) -> io::Result<(Self, Vec<String>)> {
        let mut reader = reader;
        let total_lines = reader.total_lines(mode);
        let count = initial_page.saturating_add(WINDOW_MARGIN * 2);
        let lines = reader.read_window(0, count, mode, encoding, tab_size)?;
        let state = Self {
            reader: Arc::new(Mutex::new(reader)),
            tab_size: tab_size.max(1),
            window_start: 0,
            total_lines,
        };
        Ok((state, lines))
    }

    pub(super) fn reload_around(
        &mut self,
        top: usize,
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
            .read_window(start, count, mode, encoding, self.tab_size)
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default)]
pub(super) enum Backing {
    #[default]
    Report,
    Memory {
        bytes: Arc<[u8]>,
        tab_size: Option<usize>,
    },
    Windowed(Box<WindowedState>),
}

impl Backing {
    pub(super) const fn window_start(&self) -> usize {
        match self {
            Self::Windowed(state) => state.window_start,
            Self::Report | Self::Memory { .. } => 0,
        }
    }

    pub(super) const fn total_lines(&self, in_memory_len: usize) -> usize {
        match self {
            Self::Windowed(state) => state.total_lines,
            Self::Report | Self::Memory { .. } => in_memory_len,
        }
    }

    pub(super) fn sync_window(
        &mut self,
        lines: &mut Vec<String>,
        top: usize,
        page: usize,
        mode: ViewerMode,
        encoding: TextEncoding,
    ) {
        let Self::Windowed(state) = self else {
            return;
        };
        let end = top.saturating_add(page).min(state.total_lines);
        let covered =
            top >= state.window_start && end <= state.window_start.saturating_add(lines.len());
        if !covered {
            *lines = state.reload_around(top, page, mode, encoding);
        }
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
            Self::Memory { bytes, tab_size } => {
                *lines = match mode {
                    ViewerMode::Text => decode_text_lines(bytes, encoding, *tab_size),
                    ViewerMode::Hex => format_hex_lines(bytes, 0, encoding),
                };
            }
            Self::Windowed(state) => {
                *lines = state.reload_around(top, page, mode, encoding);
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
