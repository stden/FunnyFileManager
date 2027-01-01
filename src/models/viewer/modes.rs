//! Purpose: Windowed large-file constructor and mode/encoding switchers for `Viewer`.

use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

use crate::encoding::{is_binary, TextEncoding};
use crate::scroll::{ScrollLeft, Scrolled};

use super::types::{ByteOffset, TabWidth};
use super::{backing, window, FileSize, ViewSource, ViewedFile, Viewer, ViewerMode};

impl Viewer {
    pub fn windowed(path: PathBuf, mut file: File, size: u64, tab_size: usize) -> io::Result<Self> {
        let mut head = Vec::with_capacity(64 * 1024);
        (&mut file).take(64 * 1024).read_to_end(&mut head)?;
        let encoding = TextEncoding::detect(&head);
        let mode = if is_binary(&head) {
            ViewerMode::Hex
        } else {
            ViewerMode::Text
        };
        let reader = window::WindowedFile::new(file, ByteOffset::new(size));
        let (state, lines) =
            backing::WindowedState::new(reader, TabWidth::from_raw(tab_size), mode, encoding, 24)?;
        let src = ViewSource::File(ViewedFile {
            path,
            size: FileSize::from_bytes(size),
            encoding,
        });
        Ok(Self::new(
            src,
            mode,
            lines,
            backing::Backing::Windowed(Box::new(state)),
        ))
    }

    pub fn sync_window(&mut self, page: usize) {
        let enc = self
            .viewed_file()
            .map_or(TextEncoding::Utf8, |f| f.encoding);
        self.backing
            .sync_window(&mut self.lines, self.scroll.lines(), page, self.mode, enc);
    }

    pub fn clamp(&mut self, page: usize) {
        self.scroll_down(0, page);
        self.sync_window(page);
    }

    pub fn toggle_hex(&mut self, page: usize) {
        if self.image.is_some() || !matches!(self.source, ViewSource::File(_)) {
            return;
        }
        self.mode = match self.mode {
            ViewerMode::Text => ViewerMode::Hex,
            ViewerMode::Hex => ViewerMode::Text,
        };
        self.col = ScrollLeft::LEFT;
        self.rebuild_lines(page);
    }

    pub fn toggle_oem_ansi(&mut self, page: usize) {
        self.set_encoding(page, TextEncoding::oem_ansi_toggle);
    }

    pub fn cycle_encoding(&mut self, page: usize) {
        self.set_encoding(page, backing::next_encoding);
    }

    fn set_encoding(&mut self, page: usize, next: fn(TextEncoding) -> TextEncoding) {
        if self.image.is_some() {
            return;
        }
        let ViewSource::File(file) = &mut self.source else {
            return;
        };
        file.encoding = next(file.encoding);
        self.rebuild_lines(page);
    }

    fn rebuild_lines(&mut self, page: usize) {
        let enc = self
            .viewed_file()
            .map_or(TextEncoding::Utf8, |f| f.encoding);
        *self.highlights.borrow_mut() = crate::highlight::cache::HighlightCache::default();
        self.backing
            .rebuild(&mut self.lines, self.scroll.lines(), page, self.mode, enc);
        self.scroll_down(0, page);
        self.sync_window(page);
    }
}
