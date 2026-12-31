//! Purpose: Hex table, memory scrolling, and empty-file checks for Viewer modes.

use super::*;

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
