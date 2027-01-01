//! Bounded UTF-8 text stream reading and typed line-window results for file reads.

use crate::conversions::saturating_u64;
use rmcp::ErrorData as McpError;
use std::io::{self, Read as _};

/// Whether a line-range read reached the end of the file or more lines remain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReadEnd {
    MoreAvailable,
    ReachedEof,
}

impl ReadEnd {
    pub(super) const fn from_eof(reached_eof: bool) -> Self {
        if reached_eof {
            Self::ReachedEof
        } else {
            Self::MoreAvailable
        }
    }

    pub(super) const fn reached_end(self) -> bool {
        matches!(self, Self::ReachedEof)
    }
}

/// Lines read from a file window together with EOF status.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct LineWindow {
    pub lines: Vec<String>,
    pub end: ReadEnd,
}

/// Sliced text window and total line count produced by `view_file`.
pub(super) struct LineSlice {
    pub total_lines: usize,
    pub lines_returned: usize,
    pub content: String,
}

pub(super) fn slice_lines(raw: &str, offset: usize, limit: usize) -> LineSlice {
    let mut total_lines = 0usize;
    let mut lines_returned = 0usize;
    let mut content = String::with_capacity(raw.len().min(64 * 1024));
    for line in raw.lines() {
        if total_lines >= offset && lines_returned < limit {
            if lines_returned > 0 {
                content.push('\n');
            }
            content.push_str(line);
            lines_returned += 1;
        }
        total_lines += 1;
    }
    LineSlice {
        total_lines,
        lines_returned,
        content,
    }
}

pub(super) fn read_bounded_utf8(reader: impl io::Read, max_bytes: u64) -> Result<String, McpError> {
    let mut buf = Vec::new();
    reader
        .take(max_bytes + 1)
        .read_to_end(&mut buf)
        .map_err(crate::tools::io_error)?;
    if saturating_u64(buf.len()) > max_bytes {
        return Err(McpError::invalid_params(
            format!(
                "file too large: exceeds max {}",
                crate::conversions::format_size(max_bytes)
            ),
            None,
        ));
    }
    String::from_utf8(buf)
        .map_err(|e| McpError::invalid_params(format!("file is not valid UTF-8: {e}"), None))
}
