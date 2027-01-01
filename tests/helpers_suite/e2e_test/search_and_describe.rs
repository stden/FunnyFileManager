//! Purpose: E2E find-file content search, file description editing, and quick search.

use super::*;

#[test]
fn e2e_alt_f7_find_file_by_content_opens_match_in_viewer() {
    let (left, right) = fixture(&[("other.txt", "haystack\n")]);
    let nested = left.path().join("nested");
    fs::create_dir(&nested).expect("nested");
    fs::write(nested.join("match.txt"), "prefix\nneedle-token\n").expect("match file");

    let mut events = vec![
        key_with(KeyCode::F(7), KeyModifiers::ALT),
        key(KeyCode::Tab),
    ];
    events.extend(typed("needle-token"));
    events.extend([key(KeyCode::Enter), key(KeyCode::Enter)]);
    let screen = run_until(left.path(), right.path(), events);

    assert!(
        screen.contains("needle-token"),
        "opening search match should display file contents in viewer:\n{screen}"
    );
}

#[test]
fn e2e_ctrl_z_describe_writes_descript_ion_sidecar() {
    let (left, right) = fixture(&[("readme.txt", "hello")]);

    let mut events = vec![
        key(KeyCode::Down),
        key_with(KeyCode::Char('z'), KeyModifiers::CONTROL),
    ];
    events.extend(typed("project notes"));
    events.push(key(KeyCode::Enter));
    events.extend(quit());
    run(left.path(), right.path(), events);

    let sidecar = fs::read_to_string(left.path().join("Descript.ion")).expect("Descript.ion");
    assert!(
        sidecar.contains("readme.txt project notes"),
        "unexpected sidecar contents: {sidecar:?}"
    );
}

#[test]
fn e2e_quick_search_jumps_cursor_to_matching_entry() {
    let (left, right) = fixture(&[("alpha.txt", "a"), ("zebra.txt", "z")]);

    let mut events = vec![
        key_with(KeyCode::Char('z'), KeyModifiers::ALT),
        key(KeyCode::F(5)),
        key(KeyCode::Enter),
    ];
    events.extend(quit());
    run(left.path(), right.path(), events);

    assert!(right.path().join("zebra.txt").exists());
    assert!(!right.path().join("alpha.txt").exists());
}
