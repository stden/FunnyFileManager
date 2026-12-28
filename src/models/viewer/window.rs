//! Purpose: Bounded-memory random-access window over regular files larger than 10 MB.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

use super::hex::{format_hex_lines, EMPTY_FILE};
use super::types::{ByteOffset, LineWindow, TabWidth};
use super::ViewerMode;
use crate::encoding::TextEncoding;

mod index;
mod slice;

#[cfg(test)]
mod tests;

use index::LineIndex;

pub(super) const CHUNK_BYTES: usize = 64 * 1024;
const MAX_WINDOW_BYTES: usize = 4 * 1024 * 1024;

pub(super) struct WindowedFile {
    file: File,
    size: ByteOffset,
    hex_lines: usize,
    text_index: Option<LineIndex>,
}

impl WindowedFile {
    pub(super) fn new(file: File, size: ByteOffset) -> Self {
        let hex_lines = usize::try_from(size.get().div_ceil(16))
            .unwrap_or(usize::MAX)
            .max(1);
        Self {
            file,
            size,
            hex_lines,
            text_index: None,
        }
    }

    pub(super) fn total_lines(&mut self, mode: ViewerMode) -> usize {
        match mode {
            ViewerMode::Hex => self.hex_lines,
            ViewerMode::Text => {
                if self.text_index.is_none() {
                    self.text_index = LineIndex::build(&mut self.file, self.size).ok();
                }
                self.text_index.as_ref().map_or(1, |idx| idx.total_lines)
            }
        }
    }

    pub(super) fn read_window(
        &mut self,
        window: LineWindow,
        mode: ViewerMode,
        encoding: TextEncoding,
        tabs: TabWidth,
    ) -> io::Result<Vec<String>> {
        match mode {
            ViewerMode::Hex => self.read_hex_window(window, encoding),
            ViewerMode::Text => self.read_text_window(window, encoding, tabs),
        }
    }

    fn read_hex_window(
        &mut self,
        window: LineWindow,
        encoding: TextEncoding,
    ) -> io::Result<Vec<String>> {
        let base = ByteOffset::new(
            u64::try_from(window.start.get())
                .unwrap_or(u64::MAX)
                .saturating_mul(16),
        );
        if base >= self.size {
            return Ok(if base.is_zero() {
                vec![EMPTY_FILE.to_owned()]
            } else {
                Vec::new()
            });
        }
        let max_bytes = window.count.saturating_mul(16).min(MAX_WINDOW_BYTES);
        let bytes = read_range(&mut self.file, base, max_bytes)?;
        Ok(format_hex_lines(&bytes, base, encoding))
    }

    fn read_text_window(
        &mut self,
        window: LineWindow,
        encoding: TextEncoding,
        tabs: TabWidth,
    ) -> io::Result<Vec<String>> {
        let index = match self.text_index {
            Some(ref index) => index,
            None => self
                .text_index
                .insert(LineIndex::build(&mut self.file, self.size)?),
        };
        let cp = index.checkpoint_before(window.start);
        let end_offset = index.end_offset_after(window.end(), self.size);
        let span = usize::try_from(end_offset.distance_from(cp.offset))
            .unwrap_or(MAX_WINDOW_BYTES)
            .min(MAX_WINDOW_BYTES);
        let bytes = read_range(&mut self.file, cp.offset, span)?;
        let skip = window.start.distance_from(cp.line);
        Ok(slice::decode_sliced_text_window(
            &bytes,
            skip,
            window.count,
            window.start,
            encoding,
            tabs,
        ))
    }
}

fn read_range(file: &mut File, offset: ByteOffset, max_bytes: usize) -> io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(offset.get()))?;
    let mut buf = Vec::with_capacity(max_bytes.min(CHUNK_BYTES));
    file.take(u64::try_from(max_bytes).unwrap_or(u64::MAX))
        .read_to_end(&mut buf)?;
    Ok(buf)
}
