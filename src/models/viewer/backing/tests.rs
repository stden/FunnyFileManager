//! A damaged file window remains printable and returns an empty page.

use super::*;

#[test]
fn an_unavailable_file_window_does_not_break_the_viewer() {
    let file = tempfile::tempfile().unwrap();
    let (mut state, _) = WindowedState::new(
        WindowedFile::new(file, 0),
        4,
        ViewerMode::Text,
        TextEncoding::Utf8,
        24,
    )
    .unwrap();
    assert_eq!(format!("{state:?}"), "WindowedState(<file>)");
    let reader = Arc::clone(&state.reader);
    assert!(std::thread::spawn(move || {
        let _lock = reader.lock().unwrap();
        panic!("reader failed");
    })
    .join()
    .is_err());
    assert_eq!(
        state.reload_around(0, 3, ViewerMode::Text, TextEncoding::Utf8),
        Vec::<String>::new()
    );
}
