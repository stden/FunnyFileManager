//! Read error propagation for `WindowedFile` on write-only file handles.

use super::*;

#[test]
fn windowed_file_propagates_read_errors_on_write_only_handle() -> io::Result<()> {
    let dir = tempfile::TempDir::new()?;
    let path = dir.path().join("data.txt");
    std::fs::write(&path, b"hello\nworld\n")?;
    let write_only = std::fs::OpenOptions::new().write(true).open(&path)?;
    let mut reader = window::WindowedFile::new(write_only, types::ByteOffset::new(12));
    let win = LineWindow::new(LineNumber::ZERO, 5);
    let tab = TabWidth::from_raw(4);
    assert!(reader
        .read_window(win, ViewerMode::Hex, TextEncoding::Utf8, tab)
        .is_err());
    assert!(reader
        .read_window(win, ViewerMode::Text, TextEncoding::Utf8, tab)
        .is_err());
    Ok(())
}
