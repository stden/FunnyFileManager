//! Purpose: The active panel discovers Rust cache roots without a whole-folder fallback.
use super::assert_kept;
#[cfg(unix)]
use super::{clean, write};
use crate::models::{CleanupCandidate, CleanupKind, FileSize};
use crate::ops::disk_cleanup::{files, measure};
use crate::test_support::disk_cleanup::dialog;
#[cfg(unix)]
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn rows(folder: &Path) -> Vec<CleanupCandidate> {
    let offered = files::project::candidates(folder, &[]).unwrap();
    let mut list = dialog(offered);
    measure(&mut list, folder);
    list.candidates
        .into_iter()
        .filter(CleanupCandidate::exists)
        .collect()
}

#[test]
fn an_sccache_under_the_panel_never_gets_a_second_whole_directory_row() {
    let temp = TempDir::new().unwrap();
    let dir = temp.path().join(".cache/sccache");
    let object = super::sccache::cache(&dir);
    for folder in [temp.path(), &temp.path().join(".cache"), &dir] {
        let offered = rows(folder);
        assert_eq!(offered.len(), 1);
        assert_eq!(offered[0].label, "sccache (>24h)");
        assert_eq!(offered[0].size(), Some(FileSize::from_bytes(5)));
        let extra = files::project::candidates(folder, &offered).unwrap();
        assert!(extra
            .iter()
            .all(|row| matches!(row.kind, CleanupKind::Temp(_))));
    }
    assert_kept(&object, b"cache");
}

#[cfg(unix)]
fn cargo_target(path: &Path) {
    write(
        &path.join(".rustc_info.json"),
        br#"{"rustc_fingerprint":1}"#,
    );
    write(&path.join("debug/.cargo-lock"), b"");
    write(&path.join("debug/app"), b"binary");
    super::sccache::old_file(&path.join("debug/deps/libexample-0123456789abcdef.rlib"));
}

#[cfg(unix)]
#[test]
fn cargo_root_and_target_subfolder_offer_only_unused_intermediates() {
    let temp = TempDir::new().unwrap();
    let dir = temp.path().join("target");
    cargo_target(&dir);
    let from_project = rows(temp.path());
    assert_eq!(from_project.len(), 1);
    let mut in_target = rows(&dir);
    assert_eq!(in_target.len(), 1);
    let row = &mut in_target[0];
    assert_eq!(row.label, "Cargo intermediates (>24h)");
    assert!(!row.is_checked());
    assert_eq!(row.size(), Some(FileSize::from_bytes(5)));
    row.toggle_checked();
    let app = clean(in_target);
    assert_eq!(app.status.to_string(), "Freed 5 B");
    assert!(!dir
        .join("debug/deps/libexample-0123456789abcdef.rlib")
        .exists());
    assert_kept(&dir.join("debug/app"), b"binary");
}

#[cfg(unix)]
#[test]
fn cargo_target_rechecks_the_lock_when_running() {
    let temp = TempDir::new().unwrap();
    cargo_target(temp.path());
    let mut offered = rows(temp.path());
    offered[0].toggle_checked();
    let busy = fs::File::open(temp.path().join("debug/.cargo-lock")).unwrap();
    busy.lock().unwrap();
    let app = clean(offered);
    assert_eq!(app.status.to_string(), "Freed 0 B");
    assert!(temp
        .path()
        .join("debug/deps/libexample-0123456789abcdef.rlib")
        .exists());
}

#[test]
fn a_link_to_an_active_build_folder_is_not_scanned_for_deletion() {
    let temp = TempDir::new().unwrap();
    let dir = temp.path().join("real");
    let file = super::sccache::cache(&dir);
    let alias = temp.path().join("alias");
    crate::test_support::make_dir_link(&dir, &alias).unwrap();
    assert!(files::project::candidates(&alias, &[]).is_err());
    assert_kept(&file, b"cache");
}

#[cfg(unix)]
#[test]
fn a_scanned_object_replaced_even_with_an_old_hash_is_skipped() {
    let temp = TempDir::new().unwrap();
    let file = super::sccache::cache(temp.path());
    let cache = crate::ops::sccache::scan(temp.path()).unwrap();
    let object = &cache.objects[0];
    fs::rename(&file, temp.path().join("original")).unwrap();
    super::sccache::old_file(&file);
    assert_eq!(
        cache.remove(object, std::time::SystemTime::now()).unwrap(),
        0
    );
    assert_kept(&file, b"cache");
}

#[test]
fn build_cache_requires_preview_and_opt_in() {
    let candidate =
        CleanupCandidate::build_cache(crate::models::BuildCache::Sccache, "cache".into());
    assert!(!candidate.exists());
    assert!(!candidate.kind.starts_checked());
    assert!(matches!(
        candidate.kind,
        CleanupKind::BuildCache { preview: None, .. }
    ));
}
