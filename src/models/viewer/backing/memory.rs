//! Purpose: In-memory hex windowing and mode rebuild helpers for `Backing::Memory`.

use super::super::hex::{decode_text_lines, format_hex_window};
use super::super::types::{LineNumber, LineWindow, TabExpansion};
use super::{ViewerMode, INITIAL_HEX_WINDOW, WINDOW_MARGIN};
use crate::encoding::TextEncoding;

pub(super) fn rebuild_memory(
    bytes: &[u8],
    tabs: TabExpansion,
    window_start: &mut LineNumber,
    top: LineNumber,
    page: usize,
    mode: ViewerMode,
    encoding: TextEncoding,
) -> Vec<String> {
    match mode {
        ViewerMode::Text => {
            *window_start = LineNumber::ZERO;
            decode_text_lines(bytes, encoding, tabs)
        }
        ViewerMode::Hex => {
            let window = hex_range(top, page);
            *window_start = window.start;
            format_hex_window(bytes, window, encoding)
        }
    }
}

fn hex_range(top: LineNumber, page: usize) -> LineWindow {
    LineWindow::new(
        top.saturating_sub(WINDOW_MARGIN),
        page.saturating_add(WINDOW_MARGIN * 2)
            .max(INITIAL_HEX_WINDOW),
    )
}
