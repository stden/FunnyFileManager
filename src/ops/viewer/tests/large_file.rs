//! Unit tests: F3 opens files >10 MB via windowed mode and viewer hotkeys work.

use super::*;
use crate::models::ViewerMode;
use std::io::Write;

#[test]
fn f3_opens_over_10mb_text_file_in_windowed_mode_and_handles_keys() -> io::Result<()> {
    let temp = TempDir::new()?;
    let path = temp.path().join("huge.txt");
    let mut file = fs::File::create(&path)?;
    for i in 0..4_800_usize {
        writeln!(file, "line-{i:04}-{}", "a".repeat(2300))?;
    }
    drop(file);

    let panel = crate::models::Panel::new(temp.path().to_path_buf())?;
    let mut app = App::with_panels(panel.clone(), panel);
    view_path(&mut app, path.clone())?;

    let viewer = app.get_viewer().expect("large file opens");
    assert_eq!(viewer.mode, ViewerMode::Text);
    assert_eq!(viewer.total_lines(), 4_800);
    assert_eq!(app.status, Status::Viewing(path.display().to_string()));

    crate::popup::viewer::apply(&mut app, crate::action::viewer::ViewerCommand::ToggleHex);
    assert_eq!(app.get_viewer().expect("viewer").mode, ViewerMode::Hex);
    crate::popup::viewer::apply(
        &mut app,
        crate::action::viewer::ViewerCommand::ToggleOemAnsi,
    );
    assert_eq!(
        app.get_viewer()
            .expect("viewer")
            .viewed_file()
            .expect("f")
            .encoding,
        crate::encoding::TextEncoding::Oem866
    );
    Ok(())
}
