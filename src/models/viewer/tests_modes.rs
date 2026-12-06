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
