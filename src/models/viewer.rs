//! Purpose: Built-in file viewer state (F3): text, hex dump, encodings, images, and >10 MB windows.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

use super::{FileSize, Viewport};
use crate::encoding::{is_binary, TextEncoding};
use crate::scroll::{ScrollLeft, ScrollTop, Scrolled};

mod backing;
mod hex;
mod modes;
mod window;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ViewerMode {
    #[default]
    Text,
    Hex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewedFile {
    pub path: PathBuf,
    pub size: FileSize,
    pub encoding: TextEncoding,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewSource {
    Report(String),
    File(ViewedFile),
}

#[derive(Debug, Clone)]
pub struct Viewer {
    pub source: ViewSource,
    pub mode: ViewerMode,
    pub lines: Vec<String>,
    pub scroll: ScrollTop,
    pub col: ScrollLeft,
    pub highlights: RefCell<crate::highlight::cache::HighlightCache>,
    pub image: Option<super::ImageState>,
    pub image_zoom: u8,
    pub image_pan: (u32, u32),
    pub gallery: Option<super::Gallery>,
    backing: backing::Backing,
}

impl Viewer {
    pub const CHROME_ROWS: u16 = 1;

    #[must_use]
    pub fn report(title: impl Into<String>, lines: Vec<String>) -> Self {
        Self::new(
            ViewSource::Report(title.into()),
            ViewerMode::Text,
            lines,
            backing::Backing::Report,
        )
    }

    #[must_use]
    pub fn file(path: PathBuf, bytes: &[u8]) -> Self {
        let (encoding, lines) = hex::detect_and_decode_lines(bytes, None);
        let size = FileSize::from_bytes(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        let back = backing::Backing::Memory {
            bytes: Arc::from(bytes),
            tab_size: None,
        };
        Self::new(
            ViewSource::File(ViewedFile {
                path,
                size,
                encoding,
            }),
            ViewerMode::Text,
            lines,
            back,
        )
    }

    #[must_use]
    pub fn file_with_options(path: PathBuf, bytes: &[u8], tab_size: usize) -> Self {
        let tab = Some(tab_size.max(1));
        let (encoding, mode, lines) = if is_binary(bytes) {
            let enc = TextEncoding::detect(bytes);
            (enc, ViewerMode::Hex, hex::format_hex_lines(bytes, 0, enc))
        } else {
            let (enc, decoded) = hex::detect_and_decode_lines(bytes, tab);
            (enc, ViewerMode::Text, decoded)
        };
        let size = FileSize::from_bytes(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        let back = backing::Backing::Memory {
            bytes: Arc::from(bytes),
            tab_size: tab,
        };
        Self::new(
            ViewSource::File(ViewedFile {
                path,
                size,
                encoding,
            }),
            mode,
            lines,
            back,
        )
    }

    #[must_use]
    pub fn image(path: PathBuf) -> Self {
        let mut viewer = Self::file(path, &[]);
        viewer.image = Some(super::ImageState::Pending);
        viewer
    }

    fn new(
        source: ViewSource,
        mode: ViewerMode,
        lines: Vec<String>,
        backing: backing::Backing,
    ) -> Self {
        Self {
            source,
            mode,
            lines,
            scroll: ScrollTop::TOP,
            col: ScrollLeft::LEFT,
            highlights: RefCell::default(),
            image: None,
            image_zoom: 1,
            image_pan: (0, 0),
            gallery: None,
            backing,
        }
    }

    #[must_use]
    pub fn page_for(viewport: Viewport) -> usize {
        usize::from(viewport.rows().saturating_sub(Self::CHROME_ROWS)).max(1)
    }

    #[must_use]
    pub const fn window_start(&self) -> usize {
        self.backing.window_start()
    }

    #[must_use]
    pub fn total_lines(&self) -> usize {
        self.backing.total_lines(self.lines.len())
    }

    #[must_use]
    pub fn title(&self) -> &str {
        match &self.source {
            ViewSource::Report(t) => t,
            ViewSource::File(f) => f.path.file_name().and_then(|n| n.to_str()).unwrap_or(""),
        }
    }

    #[must_use]
    pub const fn viewed_file(&self) -> Option<&ViewedFile> {
        match &self.source {
            ViewSource::File(f) => Some(f),
            ViewSource::Report(_) => None,
        }
    }
}

impl Default for Viewer {
    fn default() -> Self {
        Self::report(String::new(), Vec::new())
    }
}

impl Scrolled for Viewer {
    fn position(&mut self) -> (&mut ScrollTop, &mut ScrollLeft) {
        (&mut self.scroll, &mut self.col)
    }
    fn line_count(&self) -> usize {
        self.total_lines()
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_modes;
#[cfg(test)]
mod tests_report;
