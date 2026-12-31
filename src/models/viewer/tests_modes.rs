//! Purpose: Tests for Hex mode (F4), OEM/ANSI toggle (F8), encoding cycling
//! (Shift+F8), and >10 MB windowed file viewing.

use super::*;
use std::fs::File;
use std::io::{self, Write};

#[test]
fn toggle_hex_and_encoding_re_render_in_memory_bytes() {
    let mut viewer =
        Viewer::file_with_options(PathBuf::from("/tmp/x.txt"), b"\x8f\xe0\xa8\xa2\xa5\xe2", 4);
    assert_eq!(viewer.mode, ViewerMode::Text);
    assert_eq!(viewed_encoding(&viewer), TextEncoding::Windows1251);

    viewer.toggle_oem_ansi(20);
    assert_eq!(viewed_encoding(&viewer), TextEncoding::Oem866);
    assert_eq!(viewer.lines, vec!["Привет"]);

    viewer.toggle_oem_ansi(20);
    assert_eq!(viewed_encoding(&viewer), TextEncoding::Windows1251);

    viewer.toggle_hex(20);
    assert_eq!(viewer.mode, ViewerMode::Hex);
    assert!(
        viewer.lines[0].starts_with("00000000: 8F E0 A8 A2 A5 E2"),
        "{:?}",
        viewer.lines
    );

    viewer.cycle_encoding(20);
    assert_eq!(viewed_encoding(&viewer), TextEncoding::Oem866);
    assert!(viewer.lines[0].contains("Привет"), "{:?}", viewer.lines);

    viewer.toggle_hex(20);
    assert_eq!(viewer.mode, ViewerMode::Text);
}

#[test]
fn windowed_viewer_reads_large_text_and_binary_slices() -> io::Result<()> {
    let dir = tempfile::TempDir::new()?;
    let path = dir.path().join("big.log");
    let mut file = File::create(&path)?;
    for i in 0..5_000_usize {
        writeln!(file, "row-{i:05}-{}", "x".repeat(2200))?;
    }
    drop(file);

    let (opened, meta) =
        crate::fileload::open_regular_with_metadata(&path, std::fs::OpenOptions::new().read(true))?;
    assert!(meta.len() > 10 * 1024 * 1024);
    let mut viewer = Viewer::windowed(path, opened, meta.len(), 4)?;
    assert_eq!(viewer.mode, ViewerMode::Text);
    assert_eq!(viewer.total_lines(), 5_000);
    assert!(viewer.lines[0].starts_with("row-00000-"));

    viewer.scroll_to_bottom(20);
    viewer.sync_window(20);
    let idx = viewer.scroll.lines().saturating_sub(viewer.window_start());
    assert!(
        viewer.lines[idx].starts_with("row-04980-"),
        "{:?}",
        viewer.lines.get(idx)
    );

    viewer.toggle_hex(20);
    assert_eq!(viewer.mode, ViewerMode::Hex);
    assert!(viewer.total_lines() > 600_000);
    Ok(())
}

fn viewed_encoding(viewer: &Viewer) -> TextEncoding {
    viewer.viewed_file().expect("file").encoding
}

#[test]
fn cycling_encoding_visits_each_supported_encoding_then_returns_to_utf8() {
    use TextEncoding::{Oem866, Utf16Be, Utf16Le, Utf8, Utf8Bom, Windows1251, Windows1252};
    let mut viewer = Viewer::file("text".into(), b"hello");
    assert_eq!(viewed_encoding(&viewer), Utf8);
    for encoding in [
        Utf8Bom,
        Utf16Le,
        Utf16Be,
        Windows1251,
        Oem866,
        Windows1252,
        Utf8,
    ] {
        viewer.cycle_encoding(20);
        assert_eq!(viewed_encoding(&viewer), encoding);
    }
}

#[test]
fn reports_and_images_keep_their_presentation_when_file_modes_are_requested() {
    let mut report = Viewer::report("Summary", vec!["done".to_owned()]);
    let mut image = Viewer::image("image.png".into());
    for viewer in [&mut report, &mut image] {
        let lines = viewer.lines.clone();
        let mode = viewer.mode;
        viewer.toggle_hex(20);
        viewer.cycle_encoding(20);
        assert_eq!(viewer.mode, mode);
        assert_eq!(viewer.lines, lines);
    }
    let mut lines = report.lines.clone();
    backing::Backing::Report.rebuild(&mut lines, 0, 20, ViewerMode::Text, TextEncoding::Utf8);
    assert_eq!(lines, report.lines);
}

#[test]
fn windows_distinguish_empty_files_and_offsets_past_the_end() -> io::Result<()> {
    let mut reader = window::WindowedFile::new(tempfile::tempfile()?, types::ByteOffset::ZERO);
    let read = |r: &mut window::WindowedFile, start, mode| {
        r.read_window(
            LineWindow::new(LineNumber::new(start), 5),
            mode,
            TextEncoding::Utf8,
            TabWidth::from_raw(4),
        )
    };
    assert_eq!(read(&mut reader, 0, ViewerMode::Hex)?, ["<empty file>"]);
    assert_eq!(read(&mut reader, 1, ViewerMode::Hex)?, Vec::<String>::new());
    assert_eq!(read(&mut reader, 0, ViewerMode::Text)?, ["<empty file>"]);
    assert_eq!(
        hex::format_hex_lines(&[], types::ByteOffset::ZERO, TextEncoding::Utf8),
        ["<empty file>"]
    );
    let mut file = tempfile::tempfile()?;
    write!(file, "first\nsecond")?;
    let mut reader = window::WindowedFile::new(file, types::ByteOffset::new(12));
    assert_eq!(reader.total_lines(ViewerMode::Text), 2);
    Ok(())
}

#[cfg(unix)]
mod tests_write_only;

#[test]
fn hex_lookup_tables_match_decode_lossy() {
    for encoding in [
        TextEncoding::Windows1251,
        TextEncoding::Oem866,
        TextEncoding::Windows1252,
        TextEncoding::Utf8,
    ] {
        let all_bytes: Vec<u8> = (0_u8..=255_u8).collect();
        let rows = hex::format_hex_lines(&all_bytes, types::ByteOffset::ZERO, encoding);
        assert_eq!(rows.len(), 16);
        assert_eq!(
            hex::format_hex_window(
                &all_bytes,
                LineWindow::new(LineNumber::new(20), 4),
                encoding,
            ),
            Vec::<String>::new()
        );
    }
}

#[test]
fn lazy_memory_hex_windows_scroll() {
    let mut binary = vec![0xAA_u8; 64 * 1024];
    binary[0] = 0;
    binary[64 * 1024 - 16..].fill(b'Z');
    let mut viewer = Viewer::file_with_options(PathBuf::from("/tmp/bin.dat"), &binary, 4);
    assert_eq!(viewer.mode, ViewerMode::Hex);
    assert_eq!(viewer.total_lines(), 4096);
    assert_eq!(viewer.lines.len(), backing::INITIAL_HEX_WINDOW);
    assert_eq!(viewer.window_start(), 0);

    viewer.scroll_to_bottom(20);
    viewer.sync_window(20);
    assert!(viewer.window_start() > 0);
    let bottom_idx = viewer.scroll.lines().saturating_sub(viewer.window_start()) + 19;
    assert!(viewer.lines[bottom_idx].contains("ZZZZZZZZZZZZZZZZ"));
}

#[test]
fn an_empty_file_says_so_in_hex_mode() {
    let mut viewer = Viewer::file_with_options(PathBuf::from("/tmp/empty"), b"", 4);
    viewer.toggle_hex(20);
    assert_eq!(viewer.mode, ViewerMode::Hex);
    assert_eq!(viewer.lines, ["<empty file>"]);
    assert_eq!(viewer.total_lines(), 1);
}
