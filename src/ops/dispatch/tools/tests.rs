//! Tests for tools.

use super::*;

mod search_console;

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

#[test]
fn dispatches_tools_checks_panel_kind_and_handles_submit_results() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("note.md"), "# Hi").unwrap();
    std::fs::create_dir(dir.path().join("out")).unwrap();
    let panel = || crate::models::Panel::new(dir.path().to_path_buf()).unwrap();
    let mut app = App::with_panels(panel(), panel());

    run(&mut app, Tool::Markdown("note.md".into())).unwrap();
    run(&mut app, Tool::Torrents).unwrap();
    assert!(run(&mut app, Tool::Audit("missing.seo".into())).is_err());

    submit_torrent(&mut app, "missing.torrent".into(), "");
    assert!(app.status_text().starts_with("Error: "));
    submit_torrent_with(&mut app, "a.torrent".into(), "out", |_, _, _| {
        Ok(vec!["Pending: 0".into()])
    });
    assert!(app.get_viewer().is_some());

    crate::ops::sessions::open(&mut app);
    assert!(run(&mut app, Tool::Audit("site.seo".into())).is_err());
}

#[test]
fn event_log_dispatch_respects_platform_and_channel() {
    let dir = tempfile::tempdir().unwrap();
    let panel = || crate::models::Panel::new(dir.path().to_path_buf()).unwrap();
    let mut app = App::with_panels(panel(), panel());
    let events = |channel| Tool::Events {
        channel,
        filter: "*",
        limit: 5,
    };
    let result = run(&mut app, events("System"));
    #[cfg(not(windows))]
    assert_eq!(
        result.unwrap_err().to_string(),
        "Event Log requires Windows"
    );
    #[cfg(windows)]
    {
        result.unwrap();
        assert_eq!(app.get_viewer().unwrap().title(), "Windows Event Log");
        assert!(run(
            &mut app,
            events("FunnyFileManager-Nonexistent-Test-Channel")
        )
        .is_err());
    }
}

#[test]
fn missing_system_desktop_defaults_to_the_home_desktop() {
    let home = tempfile::tempdir().unwrap();
    let desktop = desktop_folder(None, || Some(home.path().to_owned()));
    assert_eq!(desktop, Some(home.path().join("Desktop")));
    assert_eq!(desktop_folder(None, || None), None);
}
