//! Purpose: Bounded-memory random-access window over regular files larger than 10 MB.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

use super::hex::{decode_text_lines, format_hex_lines, EMPTY_FILE};
use super::ViewerMode;
use crate::encoding::TextEncoding;

const CHUNK_BYTES: usize = 64 * 1024;
const CHECKPOINT_LINE_STRIDE: usize = 2048;
const MAX_WINDOW_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone)]
struct LineIndex {
    checkpoints: Vec<(usize, u64)>,
    total_lines: usize,
}

impl LineIndex {
    fn build(file: &mut File, size: u64) -> io::Result<Self> {
        file.seek(SeekFrom::Start(0))?;
        let mut checkpoints = vec![(0, 0)];
        let mut buf = vec![0_u8; CHUNK_BYTES];
        let (mut line, mut offset, mut seen_any) = (0_usize, 0_u64, false);
        loop {
            let read = file.read(&mut buf)?;
            if read == 0 {
                break;
            }
            seen_any = true;
            scan_chunk_newlines(
                buf.get(..read).unwrap_or(&[]),
                &mut line,
                &mut offset,
                &mut checkpoints,
            );
        }
        let total_lines = count_total_lines(line, seen_any, size, file)?;
        Ok(Self {
            checkpoints,
            total_lines,
        })
    }

    fn checkpoint_before(&self, target_line: usize) -> (usize, u64) {
        let idx = self
            .checkpoints
            .partition_point(|&(line, _)| line <= target_line)
            .saturating_sub(1);
        self.checkpoints.get(idx).copied().unwrap_or((0, 0))
    }

    fn end_offset_after(&self, end_line: usize, size: u64) -> u64 {
        let idx = self
            .checkpoints
            .partition_point(|&(line, _)| line <= end_line);
        self.checkpoints.get(idx).map_or(size, |&(_, off)| off)
    }
}

fn scan_chunk_newlines(
    slice: &[u8],
    line: &mut usize,
    offset: &mut u64,
    checkpoints: &mut Vec<(usize, u64)>,
) {
    for pos in memchr::memchr_iter(b'\n', slice) {
        *line = line.saturating_add(1);
        let next_offset = offset.saturating_add(u64::try_from(pos + 1).unwrap_or(0));
        if line.is_multiple_of(CHECKPOINT_LINE_STRIDE) {
            checkpoints.push((*line, next_offset));
        }
    }
    *offset = offset.saturating_add(u64::try_from(slice.len()).unwrap_or(0));
}

fn count_total_lines(
    newlines: usize,
    seen_any: bool,
    size: u64,
    file: &mut File,
) -> io::Result<usize> {
    if !seen_any || size == 0 {
        return Ok(1);
    }
    file.seek(SeekFrom::Start(size.saturating_sub(1)))?;
    let mut last = [0_u8; 1];
    let n = file.read(&mut last)?;
    let trailing_nl = n == 1 && last[0] == b'\n';
    Ok(if trailing_nl {
        newlines.max(1)
    } else {
        newlines.saturating_add(1)
    })
}

pub(super) struct WindowedFile {
    file: File,
    size: u64,
    hex_lines: usize,
    text_index: Option<LineIndex>,
}

impl WindowedFile {
    pub(super) fn new(file: File, size: u64) -> Self {
        let hex_lines = usize::try_from(size.div_ceil(16))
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
        start_line: usize,
        count: usize,
        mode: ViewerMode,
        encoding: TextEncoding,
        tab_size: usize,
    ) -> io::Result<Vec<String>> {
        match mode {
            ViewerMode::Hex => self.read_hex_window(start_line, count, encoding),
            ViewerMode::Text => self.read_text_window(start_line, count, encoding, tab_size),
        }
    }

    fn read_hex_window(
        &mut self,
        start_line: usize,
        count: usize,
        encoding: TextEncoding,
    ) -> io::Result<Vec<String>> {
        let base = u64::try_from(start_line)
            .unwrap_or(u64::MAX)
            .saturating_mul(16);
        if base >= self.size {
            return Ok(if base == 0 {
                vec![EMPTY_FILE.to_owned()]
            } else {
                Vec::new()
            });
        }
        let max_bytes = count.saturating_mul(16).min(MAX_WINDOW_BYTES);
        let bytes = read_range(&mut self.file, base, max_bytes)?;
        Ok(format_hex_lines(&bytes, base, encoding))
    }

    fn read_text_window(
        &mut self,
        start_line: usize,
        count: usize,
        encoding: TextEncoding,
        tab_size: usize,
    ) -> io::Result<Vec<String>> {
        if self.text_index.is_none() {
            self.text_index = Some(LineIndex::build(&mut self.file, self.size)?);
        }
        let Some(index) = &self.text_index else {
            return Ok(Vec::new());
        };
        let (cp_line, cp_offset) = index.checkpoint_before(start_line);
        let end_line = start_line.saturating_add(count);
        let end_offset = index.end_offset_after(end_line, self.size);
        let span = usize::try_from(end_offset.saturating_sub(cp_offset))
            .unwrap_or(MAX_WINDOW_BYTES)
            .min(MAX_WINDOW_BYTES);
        let bytes = read_range(&mut self.file, cp_offset, span)?;
        let lines = decode_text_lines(&bytes, encoding, Some(tab_size));
        let skip = start_line.saturating_sub(cp_line);
        Ok(lines.into_iter().skip(skip).take(count).collect())
    }
}

fn read_range(file: &mut File, offset: u64, max_bytes: usize) -> io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(offset))?;
    let mut buf = Vec::with_capacity(max_bytes.min(CHUNK_BYTES));
    file.take(u64::try_from(max_bytes).unwrap_or(u64::MAX))
        .read_to_end(&mut buf)?;
    Ok(buf)
}
