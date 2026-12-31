//! Purpose: Hex dump formatting, tab expansion, and decoded text line splitting.

use std::fmt::Write;
use std::sync::OnceLock;

use unicode_width::UnicodeWidthChar;

use super::types::{ByteOffset, LineWindow, TabExpansion, TabWidth};
use crate::encoding::TextEncoding;

pub(super) const EMPTY_FILE: &str = "<empty file>";
pub(super) const BYTES_PER_ROW: usize = 16;

static WIN1251_PREVIEW: OnceLock<[char; 256]> = OnceLock::new();
static OEM866_PREVIEW: OnceLock<[char; 256]> = OnceLock::new();
static WIN1252_PREVIEW: OnceLock<[char; 256]> = OnceLock::new();

pub(super) fn format_hex_window(
    bytes: &[u8],
    window: LineWindow,
    encoding: TextEncoding,
) -> Vec<String> {
    if bytes.is_empty() && window.start.is_zero() {
        return vec![EMPTY_FILE.to_owned()];
    }
    let start_byte = window.start.get().saturating_mul(BYTES_PER_ROW);
    let Some(tail) = bytes.get(start_byte..) else {
        return Vec::new();
    };
    let end_byte = window.count.saturating_mul(BYTES_PER_ROW).min(tail.len());
    let slice = tail.get(..end_byte).unwrap_or(tail);
    let base_offset = ByteOffset::new(u64::try_from(start_byte).unwrap_or(u64::MAX));
    format_hex_lines(slice, base_offset, encoding)
}

pub(super) fn format_hex_lines(
    bytes: &[u8],
    base_offset: ByteOffset,
    encoding: TextEncoding,
) -> Vec<String> {
    if bytes.is_empty() && base_offset.is_zero() {
        return vec![EMPTY_FILE.to_owned()];
    }
    bytes
        .chunks(BYTES_PER_ROW)
        .enumerate()
        .map(|(row, chunk)| format_hex_row(base_offset, row, chunk, encoding))
        .collect()
}

fn format_hex_row(
    base_offset: ByteOffset,
    row: usize,
    chunk: &[u8],
    encoding: TextEncoding,
) -> String {
    let offset = base_offset.saturating_add(u64::try_from(row * BYTES_PER_ROW).unwrap_or(0));
    let mut line = String::with_capacity(80);
    let _written = write!(line, "{:08X}: ", offset.get());
    for (col, byte) in chunk.iter().enumerate() {
        if col > 0 {
            line.push(' ');
        }
        let _written = write!(line, "{byte:02X}");
    }
    for _ in chunk.len()..BYTES_PER_ROW {
        line.push_str("   ");
    }
    line.push_str(" │ ");
    for &byte in chunk {
        line.push(preview_char(byte, encoding));
    }
    line
}

fn preview_char(byte: u8, encoding: TextEncoding) -> char {
    let table = match encoding {
        TextEncoding::Windows1251 => {
            WIN1251_PREVIEW.get_or_init(|| build_preview_table(TextEncoding::Windows1251))
        }
        TextEncoding::Oem866 => {
            OEM866_PREVIEW.get_or_init(|| build_preview_table(TextEncoding::Oem866))
        }
        TextEncoding::Windows1252 => {
            WIN1252_PREVIEW.get_or_init(|| build_preview_table(TextEncoding::Windows1252))
        }
        TextEncoding::Utf8
        | TextEncoding::Utf8Bom
        | TextEncoding::Utf16Le
        | TextEncoding::Utf16Be => {
            return if (0x20..=0x7E).contains(&byte) {
                char::from(byte)
            } else {
                '.'
            };
        }
    };
    table.get(usize::from(byte)).copied().unwrap_or('.')
}

fn build_preview_table(encoding: TextEncoding) -> [char; 256] {
    let mut table = ['.'; 256];
    for (byte, slot) in table.iter_mut().enumerate() {
        let code = u8::try_from(byte).unwrap_or(0);
        if let Some(ch) = encoding
            .decode_lossy(&[code])
            .chars()
            .next()
            .filter(|ch| !ch.is_control())
        {
            *slot = ch;
        }
    }
    table
}

pub(super) fn detect_and_decode_lines(
    bytes: &[u8],
    tabs: TabExpansion,
) -> (TextEncoding, Vec<String>) {
    let (encoding, text) = TextEncoding::detect_and_decode_lossy(bytes);
    (encoding, split_and_expand(&text, tabs))
}

pub(super) fn decode_text_lines(
    bytes: &[u8],
    encoding: TextEncoding,
    tabs: TabExpansion,
) -> Vec<String> {
    let text = encoding.decode_lossy_cow(bytes);
    split_and_expand(&text, tabs)
}

fn split_and_expand(text: &str, tabs: TabExpansion) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if lines.is_empty() {
        lines.push(EMPTY_FILE.to_owned());
        return lines;
    }
    match tabs {
        TabExpansion::Preserve => {}
        TabExpansion::Expand(width) => {
            for line in &mut lines {
                if memchr::memchr(b'\t', line.as_bytes()).is_some() {
                    *line = expand_tabs(line, width);
                }
            }
        }
    }
    lines
}

pub(super) fn expand_tabs(line: &str, tabs: TabWidth) -> String {
    let tab_size = tabs.get();
    let mut out = String::with_capacity(line.len() + tab_size);
    let mut col = 0;
    for ch in line.chars() {
        if ch == '\t' {
            let next = (col / tab_size + 1) * tab_size;
            out.extend(std::iter::repeat_n(' ', next - col));
            col = next;
        } else {
            out.push(ch);
            col += UnicodeWidthChar::width(ch).unwrap_or(0);
        }
    }
    out
}
