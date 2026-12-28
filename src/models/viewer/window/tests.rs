//! Purpose: Pin byte-sliced windowed text reads across checkpoints and encodings.

use super::super::types::{LineNumber, TabExpansion};
use super::*;
use crate::models::viewer::hex::decode_text_lines;
use std::io::Write;

#[test]
fn read_text_window_matches_full_decode_across_checkpoints_and_encodings() -> io::Result<()> {
    let mut raw = Vec::new();
    for i in 0..600_usize {
        write!(raw, "L{i:04}\tcol1\t")?;
        raw.extend_from_slice(b"\xe4\xe5\xf6\n");
    }
    let mut file = tempfile::tempfile()?;
    file.write_all(&raw)?;
    let tabs = TabWidth::from_raw(4);
    let full_cp1251 =
        decode_text_lines(&raw, TextEncoding::Windows1251, TabExpansion::Expand(tabs));

    let mut windowed =
        WindowedFile::new(file, ByteOffset::new(u64::try_from(raw.len()).unwrap_or(0)));
    assert_eq!(windowed.total_lines(ViewerMode::Text), 600);
    for (start, count) in [(0, 20), (255, 10), (510, 40), (590, 50), (600, 10)] {
        let got = windowed.read_window(
            LineWindow::new(LineNumber::new(start), count),
            ViewerMode::Text,
            TextEncoding::Windows1251,
            tabs,
        )?;
        let end = (start + count).min(full_cp1251.len());
        let expected = full_cp1251.get(start..end).unwrap_or(&[]);
        assert_eq!(got, expected, "mismatch at {start}..{end}");
    }
    assert_eq!(
        slice::decode_sliced_text_window(&raw, 0, 0, LineNumber::ZERO, TextEncoding::Utf8, tabs),
        Vec::<String>::new()
    );
    Ok(())
}

#[test]
fn utf16le_window_slices_decoded_lines() -> io::Result<()> {
    let mut utf16 = vec![0xFF_u8, 0xFE];
    for ch in "alpha\nbeta\ngamma".encode_utf16() {
        utf16.extend_from_slice(&ch.to_le_bytes());
    }
    let tabs = TabWidth::from_raw(4);
    let lines = slice::decode_sliced_text_window(
        &utf16,
        1,
        2,
        LineNumber::new(1),
        TextEncoding::Utf16Le,
        tabs,
    );
    assert_eq!(lines, ["beta", "gamma"]);
    Ok(())
}

#[test]
fn skipping_past_the_last_newline_yields_no_lines_and_zero_tab_clamps_to_one() {
    assert_eq!(TabWidth::from_raw(0).get(), 1);
    let tabs = TabWidth::from_raw(4);
    let window = |skip| {
        slice::decode_sliced_text_window(
            b"a\nb",
            skip,
            5,
            LineNumber::new(skip),
            TextEncoding::Utf8,
            tabs,
        )
    };
    assert_eq!(window(1), ["b"]);
    assert_eq!(window(2), Vec::<String>::new());
}
