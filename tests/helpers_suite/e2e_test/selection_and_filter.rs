//! Purpose: E2E mask marking, selection inversion/restore, panel filters, and sort menu.

use super::*;

#[test]
fn e2e_gray_plus_mask_marks_matching_files_for_copy() {
    let (left, right) = fixture(&[("a.rs", "ra"), ("b.rs", "rb"), ("c.txt", "tc")]);

    let mut events = vec![key(KeyCode::Char('+'))];
    events.extend(typed("*.rs"));
    events.extend([key(KeyCode::Enter), key(KeyCode::F(5)), key(KeyCode::Enter)]);
    events.extend(quit());
    run(left.path(), right.path(), events);

    assert!(right.path().join("a.rs").exists());
    assert!(right.path().join("b.rs").exists());
    assert!(!right.path().join("c.txt").exists());
}

#[test]
fn e2e_invert_and_restore_selection_workflow() {
    let (left, right) = fixture(&[("a.rs", "ra"), ("b.txt", "tb")]);

    let mut events = vec![
        key(KeyCode::Down),
        key(KeyCode::Insert),
        key(KeyCode::Char('*')),
        key_with(KeyCode::Char('m'), KeyModifiers::CONTROL),
        key(KeyCode::F(5)),
        key(KeyCode::Enter),
    ];
    events.extend(quit());
    run(left.path(), right.path(), events);

    assert!(right.path().join("a.rs").exists());
    assert!(!right.path().join("b.txt").exists());
}

#[test]
fn e2e_ctrl_i_panel_filter_hides_non_matching_files() {
    let (left, right) = fixture(&[("alpha.rs", "1"), ("beta.txt", "2")]);

    let mut events = vec![key_with(KeyCode::Char('i'), KeyModifiers::CONTROL)];
    events.extend(typed("*.rs"));
    events.push(key(KeyCode::Enter));
    let screen = run_until(left.path(), right.path(), events);

    assert!(screen.contains("alpha"), "matching entry must stay visible");
    assert!(
        !screen.contains("beta"),
        "filtered-out entry must be hidden"
    );
}

#[test]
fn e2e_ctrl_f12_sort_menu_changes_sort_mode() {
    let (left, right) = fixture(&[("small.txt", "ab"), ("large.txt", &"x".repeat(64))]);

    let events = vec![
        key_with(KeyCode::F(12), KeyModifiers::CONTROL),
        key(KeyCode::Char('s')),
    ];
    let screen = run_until(left.path(), right.path(), events);

    let small_pos = screen.find("small").expect("small.txt visible");
    let large_pos = screen.find("large").expect("large.txt visible");
    assert!(
        screen.contains("Sort: Size"),
        "status shows Sort: Size:\n{screen}"
    );
    assert!(
        large_pos < small_pos,
        "sorting by size places larger files before smaller ones:\n{screen}"
    );
}
