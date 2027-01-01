//! Purpose: Byte-level newline window slicing for non-UTF-16 windowed text reads.

use super::super::hex::decode_text_lines;
use super::super::types::{LineNumber, TabExpansion, TabWidth};
use crate::encoding::TextEncoding;

/// Extract and decode `count` lines starting at `skip` lines into `bytes`.
///
/// For byte-oriented encodings (newline byte is always `0x0A`), scanning raw
/// newlines with `memchr` avoids decoding and expanding tabs on discarded lines.
pub(super) fn decode_sliced_text_window(
    bytes: &[u8],
    skip: usize,
    count: usize,
    start_line: LineNumber,
    encoding: TextEncoding,
    tabs: TabWidth,
) -> Vec<String> {
    if count == 0 {
        return Vec::new();
    }
    let expansion = TabExpansion::Expand(tabs);
    if matches!(encoding, TextEncoding::Utf16Le | TextEncoding::Utf16Be) {
        return decode_text_lines(bytes, encoding, expansion)
            .into_iter()
            .skip(skip)
            .take(count)
            .collect();
    }
    let Some(byte_start) = start_offset_after_skip(bytes, skip) else {
        return Vec::new();
    };
    let rest = bytes.get(byte_start..).unwrap_or(&[]);
    if rest.is_empty() && !start_line.is_zero() {
        return Vec::new();
    }
    let end_rel = memchr::memchr_iter(b'\n', rest)
        .nth(count - 1)
        .map_or(rest.len(), |pos| pos + 1);
    let sliced = rest.get(..end_rel).unwrap_or(rest);
    decode_text_lines(sliced, encoding, expansion)
}

fn start_offset_after_skip(bytes: &[u8], skip: usize) -> Option<usize> {
    let Some(nl_index) = skip.checked_sub(1) else {
        return Some(0);
    };
    memchr::memchr_iter(b'\n', bytes)
        .nth(nl_index)
        .map(|pos| pos + 1)
}
