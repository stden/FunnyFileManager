//! Purpose: Exercise active-folder cleanup through the checklist and its Run action.

use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::models::{App, DiskCleanupDialog, Overlay, PanelKind, SessionsPanel};
use crate::sessions::SessionStore;
use crate::test_support::disk_cleanup::{app, candidate, dialog, run};

const TAG: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55";

fn cache(path: &Path, tag: &[u8]) {
    fs::create_dir_all(path).unwrap();
    fs::write(path.join("CACHEDIR.TAG"), tag).unwrap();
    fs::write(path.join("cache-data"), b"data").unwrap();
}

fn checklist(app: &mut App) -> &mut DiskCleanupDialog {
    let Overlay::DiskCleanup(dialog) = &mut app.overlay else {
        panic!("expected cleanup checklist");
    };
    dialog
}

#[test]
fn disk_cleanup_offers_tagged_child_caches_individually_and_opt_in() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    for (name, tag) in [
        (".cache", TAG),
        ("target", TAG),
        ("not-a-cache", &b"invalid"[..]),
    ] {
        cache(&root.join(name), tag);
    }
    cache(&root.join("subfolder/nested"), TAG);
    crate::test_support::make_dir_link(&root.join(".cache"), &root.join("cache-link")).unwrap();
    let mut app = app(root, Vec::new());
    super::super::open_dialog(
        &mut app,
        dialog(vec![candidate("Build artifacts", Path::new("target"))]),
    );

    let mut caches = checklist(&mut app)
        .candidates
        .iter_mut()
        .filter(|row| row.label == "Tagged project cache");
    let row = caches.next().expect("tagged cache");
    assert!(caches.next().is_none());
    assert_eq!(row.path, fs::canonicalize(root.join(".cache")).unwrap());
    assert!(!row.is_checked());
    row.toggle_checked();
    run(&mut app);

    assert!(!root.join(".cache").exists());
    for name in ["target", "not-a-cache", "subfolder/nested"] {
        assert!(root.join(name).join("cache-data").is_file());
    }
}

#[test]
fn disk_cleanup_rechecks_that_a_tagged_cache_is_still_tagged() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("cache");
    cache(&path, TAG);
    let mut app = app(temp.path(), Vec::new());
    super::super::open_dialog(&mut app, dialog(Vec::new()));
    let row = checklist(&mut app)
        .candidates
        .iter_mut()
        .find(|row| row.label == "Tagged project cache")
        .unwrap();
    row.toggle_checked();
    fs::write(path.join("CACHEDIR.TAG"), b"changed").unwrap();
    run(&mut app);

    assert!(path.join("cache-data").is_file());
    assert!(app.status.to_string().contains("could not be removed"));
}

#[test]
fn disk_cleanup_offers_only_top_level_regular_coverage_profiles() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("nested.profraw")).unwrap();
    fs::write(root.join("nested.profraw/keep.profraw"), b"keep").unwrap();
    fs::write(root.join("coverage.profraw"), b"12345").unwrap();
    fs::write(root.join("coverage.profdata"), b"keep").unwrap();
    let mut app = app(root, Vec::new());
    super::super::open_dialog(&mut app, dialog(Vec::new()));
    let row = checklist(&mut app)
        .candidates
        .iter_mut()
        .find(|row| row.label == "Coverage profiles")
        .unwrap();
    assert_eq!(row.size().map(crate::models::FileSize::bytes), Some(5));
    assert!(!row.is_checked());
    row.toggle_checked();
    run(&mut app);

    assert!(!root.join("coverage.profraw").exists());
    assert!(root.join("coverage.profdata").is_file());
    assert!(root.join("nested.profraw/keep.profraw").is_file());
}

#[test]
fn disk_cleanup_preserves_a_replacement_project_at_the_same_path() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("project");
    let replacement = temp.path().join("replacement");
    for folder in [&root, &replacement] {
        cache(&folder.join(".cache"), TAG);
        fs::write(folder.join("coverage.profraw"), b"profile").unwrap();
    }
    let mut app = app(&root, Vec::new());
    super::super::open_dialog(&mut app, dialog(Vec::new()));
    for row in &mut checklist(&mut app).candidates {
        row.toggle_checked();
    }
    fs::rename(&root, temp.path().join("original")).unwrap();
    fs::rename(replacement, &root).unwrap();
    run(&mut app);

    assert!(root.join(".cache/cache-data").is_file());
    assert!(root.join("coverage.profraw").is_file());
    assert!(app
        .status
        .to_string()
        .contains("2 item(s) could not be removed"));
}

#[test]
fn disk_cleanup_keeps_other_candidates_when_the_project_disappears() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("cache-file");
    fs::write(&path, b"cache").unwrap();
    let mut app = app(&temp.path().join("removed-project"), Vec::new());
    super::super::open_dialog(&mut app, dialog(vec![candidate("Cache", &path)]));

    let rows = &checklist(&mut app).candidates;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].path, path);
    assert!(rows[0].exists());
}

#[test]
fn disk_cleanup_declines_netbox_sessions() {
    let temp = TempDir::new().unwrap();
    let mut app = app(temp.path(), Vec::new());
    app.close_overlay();
    app.get_active_panel().kind = PanelKind::Sessions(Box::new(SessionsPanel::from_store(
        &SessionStore::default(),
    )));

    let error = super::super::open(&mut app).unwrap_err();
    assert_eq!(error.to_string(), "Disk cleanup needs a local folder");
    assert!(matches!(app.overlay, Overlay::None));
}
