//! Purpose: E2E quick view, tree panel, Ctrl+O console mode, bookmarks, and swap panels.

use super::*;

#[test]
fn e2e_ctrl_q_quick_view_previews_selected_file() {
    let (left, right) = fixture(&[("notes.txt", "quick-view-sentinel\nline2")]);

    let events = vec![
        key(KeyCode::Down),
        key_with(KeyCode::Char('q'), KeyModifiers::CONTROL),
    ];
    let screen = run_until(left.path(), right.path(), events);

    assert!(
        screen.contains("quick-view-sentinel"),
        "passive panel should render file preview:\n{screen}"
    );
}

#[test]
fn e2e_ctrl_t_tree_panel_navigates_to_subdirectory() {
    let (left, right) = fixture(&[]);
    let sub = left.path().join("sub");
    fs::create_dir(&sub).expect("sub dir");
    fs::write(sub.join("inside.txt"), "ok").expect("inside file");

    let events = vec![
        key_with(KeyCode::Char('t'), KeyModifiers::CONTROL),
        key(KeyCode::Right),
        key(KeyCode::Right),
        key(KeyCode::Enter),
    ];
    let screen = run_until(left.path(), right.path(), events);

    assert!(
        screen.contains("inside"),
        "Enter on tree subfolder should open it as a file panel:\n{screen}"
    );
}

#[test]
fn e2e_ctrl_o_console_mode_runs_command_and_returns() {
    let (left, right) = fixture(&[("file.txt", "hi")]);

    let mut events = vec![key_with(KeyCode::Char('o'), KeyModifiers::CONTROL)];
    events.push(key(KeyCode::Char(':')));
    events.extend(typed("echo console-e2e-marker"));
    events.push(key(KeyCode::Enter));
    let console_screen = run_until(left.path(), right.path(), events.clone());
    assert!(
        console_screen.contains("console-e2e-marker"),
        "console transcript should display command output:\n{console_screen}"
    );

    events.push(key_with(KeyCode::Char('o'), KeyModifiers::CONTROL));
    events.extend(quit());
    let panel_screen = run(left.path(), right.path(), events);
    assert!(panel_screen.contains("file"));
}

#[test]
fn e2e_bookmarks_and_swap_panels_round_trip() {
    let (left, right) = fixture(&[("left_only.txt", "l")]);
    fs::write(right.path().join("right_only.txt"), "r").expect("seed right");
    fs::create_dir(left.path().join("sub")).expect("sub dir");

    let mut events = vec![key(KeyCode::Char(':'))];
    events.extend(typed("bookmark set 1"));
    events.extend([key(KeyCode::Enter), key(KeyCode::Down), key(KeyCode::Enter)]);
    events.push(key(KeyCode::Char(':')));
    events.extend(typed("bookmark go 1"));
    events.extend([
        key(KeyCode::Enter),
        key_with(KeyCode::Char('u'), KeyModifiers::CONTROL),
    ]);
    let screen = run_until(left.path(), right.path(), events);

    let right_pos = screen.find("right_only").expect("right file visible");
    let left_pos = screen.find("left_only").expect("left file visible");
    assert!(
        right_pos < left_pos,
        "Ctrl+U swaps right_only to the left side:\n{screen}"
    );
}
