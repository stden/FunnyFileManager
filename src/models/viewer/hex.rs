//! Purpose: Hex dump formatting, tab expansion, and decoded text line splitting.

use std::fmt::Write;

use unicode_width::UnicodeWidthChar;

use crate::encoding::TextEncoding;

pub(super) const EMPTY_FILE: &str = "<empty file>";
const BYTES_PER_ROW: usize = 16;

pub(super) fn format_hex_lines(
    bytes: &[u8],
    base_offset: u64,
    encoding: TextEncoding,
) -> Vec<String> {
    if bytes.is_empty() && base_offset == 0 {
        return vec![EMPTY_FILE.to_owned()];
    }
    bytes
        .chunks(BYTES_PER_ROW)
        .enumerate()
        .map(|(row, chunk)| format_hex_row(base_offset, row, chunk, encoding))
        .collect()
}

fn format_hex_row(base_offset: u64, row: usize, chunk: &[u8], encoding: TextEncoding) -> String {
    let offset = base_offset.saturating_add(u64::try_from(row * BYTES_PER_ROW).unwrap_or(0));
    let mut line = String::with_capacity(80);
    if write!(line, "{offset:08X}: ").is_err() {
        return line;
    }
    for (col, byte) in chunk.iter().enumerate() {
        if col > 0 {
            line.push(' ');
        }
        if write!(line, "{byte:02X}").is_err() {
            return line;
        }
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
    match encoding {
        TextEncoding::Windows1251 | TextEncoding::Oem866 | TextEncoding::Windows1252 => encoding
            .decode_lossy(&[byte])
            .chars()
            .next()
            .filter(|ch| !ch.is_control())
            .unwrap_or('.'),
        TextEncoding::Utf8
        | TextEncoding::Utf8Bom
        | TextEncoding::Utf16Le
        | TextEncoding::Utf16Be => {
            if (0x20..=0x7E).contains(&byte) {
                char::from(byte)
            } else {
                '.'
            }
        }
    }
}

pub(super) fn detect_and_decode_lines(
    bytes: &[u8],
    tab_size: Option<usize>,
) -> (TextEncoding, Vec<String>) {
    let (encoding, text) = TextEncoding::detect_and_decode_lossy(bytes);
    (encoding, split_and_expand(&text, tab_size))
}

pub(super) fn decode_text_lines(
    bytes: &[u8],
    encoding: TextEncoding,
    tab_size: Option<usize>,
) -> Vec<String> {
    let text = encoding.decode_lossy_cow(bytes);
    split_and_expand(&text, tab_size)
}

fn split_and_expand(text: &str, tab_size: Option<usize>) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if lines.is_empty() {
        lines.push(EMPTY_FILE.to_owned());
    } else if let Some(width) = tab_size.map(|w| w.max(1)) {
        for line in &mut lines {
            if memchr::memchr(b'\t', line.as_bytes()).is_some() {
                *line = expand_tabs(line, width);
            }
        }
    }
    lines
}

pub(super) fn expand_tabs(line: &str, tab_size: usize) -> String {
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
