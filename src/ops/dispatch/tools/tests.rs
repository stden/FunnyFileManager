//! Tests for tools.

use super::*;
#[test]
fn add_prompts_before_starting_the_network_worker() {
    let dir = tempfile::tempdir().unwrap();
    let panel = || crate::models::Panel::new(dir.path().to_path_buf()).unwrap();
    let mut app = App::with_panels(panel(), panel());
    run(&mut app, Tool::Add("a.torrent".into())).unwrap();
    let Overlay::InputPrompt(prompt) = &app.overlay else {
        panic!("expected download folder")
    };
    assert_eq!(
        prompt.purpose(),
        &InputPurpose::TorrentFolder("a.torrent".into())
    );
    if let Some(user) = directories::UserDirs::new() {
        if let Some(desktop) = user.desktop_dir() {
            assert_eq!(std::path::Path::new(prompt.input().text()), desktop);
        }
    }
}
#[test]
fn download_directory_can_be_relative_or_absolute_but_must_exist() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("My downloads");
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(destination(temp.path(), "My downloads").unwrap(), folder);
    assert_eq!(
        destination(temp.path(), folder.to_str().unwrap()).unwrap(),
        folder
    );
    assert!(destination(temp.path(), "").is_err());
    assert!(destination(temp.path(), "missing").is_err());
}
