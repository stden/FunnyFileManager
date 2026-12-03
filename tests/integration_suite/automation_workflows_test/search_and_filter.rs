//! Purpose: Automation E2E tests for content search, panel filter, quick view, and console mode.

use super::*;

fn panel_has_entry(state: &Value, side: &str, name: &str) -> bool {
    state["panels"][side]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .any(|entry| entry["name"] == name)
}

#[test]
fn find_file_by_content_opens_match_in_viewer() {
    let root = workspace();
    let nested = root.path().join("left/nested");
    fs::create_dir(&nested).unwrap();
    fs::write(
        nested.join("found.txt"),
        "before\nunique-e2e-needle\nafter\n",
    )
    .unwrap();

    let mut session = Session::start(root.path());
    session.enter("left");
    let state = session.action("panels", "find_file");
    assert_eq!(state["modal"]["kind"], "find_file");
    session.keys(&["Tab"]);
    session.text("unique-e2e-needle");
    let results = session.keys(&["Enter"]);
    assert_eq!(results["modal"]["kind"], "menu_dialog");
    assert!(screen(&results).contains("found.txt"));

    let viewer = session.keys(&["Enter"]);
    assert_eq!(viewer["modal"]["kind"], "viewer");
    assert!(screen(&viewer).contains("unique-e2e-needle"));
    session.close();
}

#[test]
fn panel_filter_and_quick_view_work_end_to_end() {
    let root = workspace();
    fs::write(root.path().join("left/code.rs"), "quick-preview-line\n").unwrap();
    fs::write(root.path().join("left/skip.txt"), "ignored").unwrap();

    let mut session = Session::start(root.path());
    session.enter("left");
    let filter_modal = session.action("panels", "filter");
    assert_eq!(filter_modal["modal"]["kind"], "filter");
    session.text("*.rs");
    let filtered = session.keys(&["Enter"]);
    assert!(panel_has_entry(&filtered, "left", "code.rs"));
    assert!(!panel_has_entry(&filtered, "left", "skip.txt"));

    session.select("code.rs");
    let preview = session.action("panels", "quick_view");
    assert!(screen(&preview).contains("quick-preview-line"));
    session.close();
}

#[test]
fn console_mode_toggles_and_runs_colon_commands() {
    let root = workspace();
    let mut session = Session::start(root.path());
    session.enter("left");

    session.action("panels", "toggle_console");
    let prompt = session.action("panels", "command_line");
    assert_eq!(prompt["modal"]["kind"], "command_line");
    session.text("pwd");
    let after_pwd = session.keys(&["Enter"]);
    assert!(
        after_pwd["status"].as_str().unwrap().contains("left"),
        "{after_pwd}"
    );

    let panels = session.action("panels", "toggle_console");
    assert_eq!(panels["modal"]["kind"], "none");
    session.select("file.txt");
    session.close();
}
