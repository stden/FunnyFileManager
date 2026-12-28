use super::*;
use std::ffi::OsString;
use std::fs;
use std::sync::{Mutex, MutexGuard, PoisonError};

static HOME_ENV_LOCK: Mutex<()> = Mutex::new(());

struct HomeEnvGuard {
    _lock: MutexGuard<'static, ()>,
    previous_home: Option<OsString>,
    previous_userprofile: Option<OsString>,
}

impl HomeEnvGuard {
    fn point_at(root: &tempfile::TempDir) -> Self {
        let lock = HOME_ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let previous_home = std::env::var_os("HOME");
        let previous_userprofile = std::env::var_os("USERPROFILE");
        std::env::set_var("HOME", root.path());
        std::env::set_var("USERPROFILE", root.path());
        Self {
            _lock: lock,
            previous_home,
            previous_userprofile,
        }
    }
}

impl Drop for HomeEnvGuard {
    fn drop(&mut self) {
        match &self.previous_home {
            Some(val) => std::env::set_var("HOME", val),
            None => std::env::remove_var("HOME"),
        }
        match &self.previous_userprofile {
            Some(val) => std::env::set_var("USERPROFILE", val),
            None => std::env::remove_var("USERPROFILE"),
        }
    }
}

fn server_at(root: &tempfile::TempDir) -> FfmServer {
    let (w, k) = (crate::WriteAccess::ReadWrite, crate::KdbxAccess::Disabled);
    FfmServer::with_config(root.path().canonicalize().unwrap(), w, k)
}

#[test]
fn invalid_bookmark_names_are_refused_before_storage_is_opened() {
    let root = tempfile::tempdir().unwrap();
    let server = server_at(&root);
    for name in [String::new(), "x".repeat(257), "line\nbreak".into()] {
        let error = server
            .set_bookmark(Parameters(BookmarkParams {
                name,
                path: Some(".".into()),
            }))
            .unwrap_err();
        assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
        assert_eq!(error.message, "invalid bookmark name");
    }
    drop(server);
}

#[test]
fn full_bookmark_storage_allows_updates_but_refuses_a_new_name() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let server = server_at(&root);
    let bookmarks: serde_json::Map<_, _> = (0..1000)
        .map(|index| {
            (
                format!("name{index}"),
                json!(root.path().display().to_string()),
            )
        })
        .collect();
    save_bookmarks(&bookmarks).unwrap();
    server
        .set_bookmark(Parameters(BookmarkParams {
            name: "name0".into(),
            path: Some(".".into()),
        }))
        .unwrap();
    let error = server
        .set_bookmark(Parameters(BookmarkParams {
            name: "extra".into(),
            path: Some(".".into()),
        }))
        .unwrap_err();
    drop(server);
    assert_eq!(error.message, "maximum of 1000 bookmarks reached");
    assert_eq!(load_bookmarks().unwrap().len(), 1000);
}

#[test]
fn bookmark_storage_failures_do_not_look_like_successful_writes() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    fs::write(root.path().join(".ffm"), b"existing file").unwrap();
    let server = server_at(&root);
    let error = server
        .set_bookmark(Parameters(BookmarkParams {
            name: "work".into(),
            path: Some(".".into()),
        }))
        .unwrap_err();
    drop(server);
    assert_eq!(error.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
    assert_eq!(
        fs::read(root.path().join(".ffm")).unwrap(),
        b"existing file"
    );
    std::env::remove_var("HOME");
    std::env::remove_var("USERPROFILE");
    assert_eq!(
        save_bookmarks(&serde_json::Map::new()).unwrap_err(),
        "cannot determine home directory"
    );
}

#[test]
fn set_bookmark_requires_path_and_new_file_write_refuses_existing_target() {
    let root = tempfile::tempdir().unwrap();
    let server = server_at(&root);
    let missing_path = server
        .set_bookmark(Parameters(BookmarkParams {
            name: "work".into(),
            path: None,
        }))
        .unwrap_err();
    drop(server);
    assert_eq!(missing_path.code, rmcp::model::ErrorCode::INVALID_PARAMS);

    let occupied = root.path().join("occupied.json");
    fs::write(&occupied, b"{}").unwrap();
    assert!(write_new_bookmark_file(&occupied, b"{}").is_err());
}

#[test]
fn corrupt_bookmarks_file_is_preserved() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let ffm_dir = root.path().join(".ffm");
    fs::create_dir_all(&ffm_dir).unwrap();
    let json_path = ffm_dir.join("bookmarks.json");
    fs::write(&json_path, b"{corrupt").unwrap();
    let server = server_at(&root);
    assert!(server.list_bookmarks().is_err());
    assert!(server
        .set_bookmark(Parameters(BookmarkParams {
            name: "ok".into(),
            path: Some(".".into())
        }))
        .is_err());
    drop(server);
    assert_eq!(fs::read(&json_path).unwrap(), b"{corrupt");
}

#[test]
fn out_of_root_bookmark_error_does_not_leak_paths() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let ffm_dir = root.path().join(".ffm");
    fs::create_dir_all(&ffm_dir).unwrap();
    let secret = outside.path().join("secret_outside_dir");
    fs::create_dir(&secret).unwrap();
    let escaped = secret.display().to_string().escape_default().to_string();
    let payload = format!(r#"{{"ext":"{escaped}"}}"#);
    fs::write(ffm_dir.join("bookmarks.json"), payload).unwrap();
    let server = server_at(&root);
    let err = server
        .get_bookmark(Parameters(BookmarkParams {
            name: "ext".into(),
            path: None,
        }))
        .unwrap_err();
    drop(server);
    assert_eq!(err.message, "bookmark points outside the allowed root");
    assert!(!err.message.contains("secret_outside_dir"));
}

#[test]
fn loading_reports_an_unreadable_store_and_is_empty_without_a_home() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    fs::create_dir_all(root.path().join(".ffm").join("bookmarks.json")).unwrap();
    let error = load_bookmarks().unwrap_err();
    assert!(error.message.starts_with("failed to read bookmarks"));
    std::env::remove_var("HOME");
    std::env::remove_var("USERPROFILE");
    assert_eq!(load_bookmarks().unwrap().len(), 0);
}

mod edge_cases;
