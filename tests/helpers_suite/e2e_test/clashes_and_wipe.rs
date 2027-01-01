//! Purpose: E2E clash-resolution and secure wipe workflows through the real event loop.

use super::*;

fn clash_fixture() -> (TempDir, TempDir) {
    let (left, right) = fixture(&[("doc.txt", "new")]);
    fs::write(right.path().join("doc.txt"), "old").expect("seed clash target");
    (left, right)
}

fn copy_with_clash_choice(left: &Path, right: &Path, choice: char) -> String {
    let mut events = vec![
        key(KeyCode::Down),
        key(KeyCode::F(5)),
        key(KeyCode::Enter),
        key(KeyCode::Char(choice)),
    ];
    events.extend(quit());
    run(left, right, events)
}

#[test]
fn e2e_f5_clash_skip_preserves_existing_destination() {
    let (left, right) = clash_fixture();
    let _screen = copy_with_clash_choice(left.path(), right.path(), 's');

    assert_eq!(
        fs::read_to_string(right.path().join("doc.txt")).unwrap(),
        "old"
    );
    assert!(left.path().join("doc.txt").exists());
}

#[test]
fn e2e_f5_clash_overwrite_replaces_existing_destination() {
    let (left, right) = clash_fixture();
    let _screen = copy_with_clash_choice(left.path(), right.path(), 'o');

    assert_eq!(
        fs::read_to_string(right.path().join("doc.txt")).unwrap(),
        "new"
    );
}

#[test]
fn e2e_f5_clash_keep_both_renames_new_copy() {
    let (left, right) = clash_fixture();
    let _screen = copy_with_clash_choice(left.path(), right.path(), 'k');

    assert_eq!(
        fs::read_to_string(right.path().join("doc.txt")).unwrap(),
        "old"
    );
    assert_eq!(
        fs::read_to_string(right.path().join("doc_1.txt")).unwrap(),
        "new"
    );
}

#[test]
fn e2e_alt_del_wipes_file_after_confirmation() {
    let (left, right) = fixture(&[("secret.txt", "sensitive payload")]);

    let mut events = vec![
        key(KeyCode::Down),
        key_with(KeyCode::Delete, KeyModifiers::ALT),
        key(KeyCode::Enter),
    ];
    events.extend(quit());
    run(left.path(), right.path(), events);

    assert!(!left.path().join("secret.txt").exists());
}

#[test]
fn e2e_alt_del_cancel_preserves_file() {
    let (left, right) = fixture(&[("secret.txt", "sensitive payload")]);

    let mut events = vec![
        key(KeyCode::Down),
        key_with(KeyCode::Delete, KeyModifiers::ALT),
        key(KeyCode::Esc),
    ];
    events.extend(quit());
    run(left.path(), right.path(), events);

    assert_eq!(
        fs::read_to_string(left.path().join("secret.txt")).unwrap(),
        "sensitive payload"
    );
}
