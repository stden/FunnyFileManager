//! Purpose: Sparse newline checkpoint index for >10 MB windowed text files.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

use super::super::types::{ByteOffset, LineCheckpoint, LineNumber};
use super::CHUNK_BYTES;

const CHECKPOINT_LINE_STRIDE: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilePresence {
    Empty,
    NonEmpty,
}

#[derive(Clone)]
pub(super) struct LineIndex {
    checkpoints: Vec<LineCheckpoint>,
    pub(super) total_lines: usize,
}

impl LineIndex {
    pub(super) fn build(file: &mut File, size: ByteOffset) -> io::Result<Self> {
        file.seek(SeekFrom::Start(0))?;
        let mut checkpoints = vec![LineCheckpoint::START];
        let mut buf = vec![0_u8; CHUNK_BYTES];
        let (mut line, mut offset, mut presence) =
            (LineNumber::ZERO, ByteOffset::ZERO, FilePresence::Empty);
        loop {
            let read = file.read(&mut buf)?;
            if read == 0 {
                break;
            }
            presence = FilePresence::NonEmpty;
            scan_chunk_newlines(
                buf.get(..read).unwrap_or(&[]),
                &mut line,
                &mut offset,
                &mut checkpoints,
            );
        }
        let total_lines = count_total_lines(line, presence, size, file)?;
        Ok(Self {
            checkpoints,
            total_lines,
        })
    }

    pub(super) fn checkpoint_before(&self, target: LineNumber) -> LineCheckpoint {
        let idx = self
            .checkpoints
            .partition_point(|cp| cp.line <= target)
            .saturating_sub(1);
        self.checkpoints
            .get(idx)
            .copied()
            .unwrap_or(LineCheckpoint::START)
    }

    pub(super) fn end_offset_after(&self, end: LineNumber, size: ByteOffset) -> ByteOffset {
        let idx = self.checkpoints.partition_point(|cp| cp.line <= end);
        self.checkpoints.get(idx).map_or(size, |cp| cp.offset)
    }
}

fn scan_chunk_newlines(
    slice: &[u8],
    line: &mut LineNumber,
    offset: &mut ByteOffset,
    checkpoints: &mut Vec<LineCheckpoint>,
) {
    for pos in memchr::memchr_iter(b'\n', slice) {
        *line = line.saturating_add(1);
        let next_offset = offset.saturating_add(u64::try_from(pos + 1).unwrap_or(0));
        if line.get().is_multiple_of(CHECKPOINT_LINE_STRIDE) {
            checkpoints.push(LineCheckpoint {
                line: *line,
                offset: next_offset,
            });
        }
    }
    *offset = offset.saturating_add(u64::try_from(slice.len()).unwrap_or(0));
}

fn count_total_lines(
    newlines: LineNumber,
    presence: FilePresence,
    size: ByteOffset,
    file: &mut File,
) -> io::Result<usize> {
    if matches!(presence, FilePresence::Empty) || size.is_zero() {
        return Ok(1);
    }
    file.seek(SeekFrom::Start(size.saturating_sub(1).get()))?;
    let mut last = [0_u8; 1];
    let n = file.read(&mut last)?;
    let trailing_nl = n == 1 && last[0] == b'\n';
    Ok(if trailing_nl {
        newlines.get().max(1)
    } else {
        newlines.get().saturating_add(1)
    })
}
