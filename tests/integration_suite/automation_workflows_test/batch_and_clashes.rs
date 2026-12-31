//! Purpose: Automation E2E tests for mask batches, clashes, rename, describe, bookmarks, and swap.

use super::*;

fn setup_split_panels(session: &mut Session) {
    session.enter("left");
    session.keys(&["Tab"]);
    session.enter("right");
    session.keys(&["Tab"]);
}

fn seed_clash_workspace(root: &Path) {
    fs::write(root.join("left/a.rs"), "new-a\n").unwrap();
    fs::write(root.join("left/b.rs"), "new-b\n").unwrap();
    fs::write(root.join("left/c.txt"), "skip-c\n").unwrap();
    fs::write(root.join("right/a.rs"), "existing\n").unwrap();
}

#[test]
fn mask_selection_and_clash_keep_both_copy_real_files() {
    let root = workspace();
    seed_clash_workspace(root.path());
    let mut session = Session::start(root.path());
    setup_split_panels(&mut session);
    assert_eq!(
        session.action("panels", "select_group")["modal"]["kind"],
        "mask_prompt"
    );
    session.text("*.rs");
    session.keys(&["Enter"]);
    assert_eq!(
        session.action("panels", "copy")["modal"]["kind"],
        "copy_prompt"
    );
    assert_eq!(session.keys(&["Enter"])["modal"]["kind"], "existing_file");
    assert_eq!(session.keys(&["K"])["modal"]["kind"], "none");
    assert_eq!(
        fs::read(root.path().join("right/a.rs")).unwrap(),
        b"existing\n"
    );
    assert_eq!(
        fs::read(root.path().join("right/a_1.rs")).unwrap(),
        b"new-a\n"
    );
    assert_eq!(
        fs::read(root.path().join("right/b.rs")).unwrap(),
        b"new-b\n"
    );
    assert!(!root.path().join("right/c.txt").exists());
    session.close();
}

#[test]
fn rename_and_describe_persist_changes_on_disk() {
    let root = workspace();
    let mut session = Session::start(root.path());
    session.enter("left");
    session.select("file.txt");

    assert_eq!(
        session.action("panels", "rename")["modal"]["kind"],
        "name_prompt"
    );
    session.text("renamed.txt");
    session.keys(&["Enter"]);
    assert!(!root.path().join("left/file.txt").exists());
    assert_eq!(
        fs::read(root.path().join("left/renamed.txt")).unwrap(),
        b"alpha\n"
    );

    session.select("renamed.txt");
    assert_eq!(
        session.action("panels", "describe")["modal"]["kind"],
        "describe"
    );
    session.text("release notes");
    session.keys(&["Enter"]);
    let sidecar = fs::read_to_string(root.path().join("left/Descript.ion")).unwrap();
    assert!(sidecar.contains("renamed.txt release notes"));
    session.close();
}

#[test]
fn bookmarks_and_swap_panels_update_panel_paths() {
    let root = workspace();
    fs::create_dir(root.path().join("left/sub")).unwrap();
    let mut session = Session::start(root.path());
    setup_split_panels(&mut session);

    session.action("panels", "command_line");
    session.text("bookmark set 3");
    session.keys(&["Enter"]);
    session.enter("sub");
    session.action("panels", "command_line");
    session.text("bookmark go 3");
    let restored = session.keys(&["Enter"]);
    assert_path(
        &restored["panels"]["left"]["path"],
        &root.path().join("left"),
    );

    let swapped = session.action("panels", "swap_panels");
    assert_path(
        &swapped["panels"]["left"]["path"],
        &root.path().join("right"),
    );
    assert_path(
        &swapped["panels"]["right"]["path"],
        &root.path().join("left"),
    );
    session.close();
}
