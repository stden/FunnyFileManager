use super::*;
use std::ffi::OsString;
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

#[test]
fn invalid_bookmark_names_are_refused_before_storage_is_opened() {
    let root = tempfile::tempdir().unwrap();
    let server = FfmServer::with_config(root.path().canonicalize().unwrap(), false, false);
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
    let server = FfmServer::with_config(root.path().canonicalize().unwrap(), false, false);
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
    let server = FfmServer::with_config(root.path().canonicalize().unwrap(), false, false);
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
    let server = FfmServer::with_config(root.path().canonicalize().unwrap(), false, false);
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
fn non_string_bookmark_entries_are_skipped_by_list_bookmarks() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let canon = root.path().canonicalize().unwrap();
    fs::create_dir_all(root.path().join(".ffm")).unwrap();
    let file = root.path().join(".ffm/bookmarks.json");
    fs::write(
        &file,
        json!({"bad": 123, "good": canon.display().to_string()}).to_string(),
    )
    .unwrap();
    let server = FfmServer::with_config(canon, false, false);
    let listed = crate::tests::tool_json(&server.list_bookmarks().unwrap());
    drop(server);
    assert_eq!(listed["count"], 1);
    assert_eq!(listed["bookmarks"][0]["name"], "good");
}

#[test]
fn save_bookmarks_surfaces_errors_when_target_is_a_directory() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let canon = root.path().canonicalize().unwrap();
    fs::create_dir_all(root.path().join(".ffm/bookmarks.json")).unwrap();
    let mut map = serde_json::Map::new();
    map.insert("good".into(), json!("."));
    assert!(save_bookmarks(&map).is_err());

    let server = FfmServer::with_config(canon, false, false);
    let del_err = server
        .delete_bookmark(Parameters(BookmarkParams {
            name: "good".into(),
            path: None,
        }))
        .unwrap_err();
    drop(server);
    assert_eq!(del_err.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
}

#[cfg(unix)]
#[test]
fn delete_bookmark_surfaces_save_errors_when_file_is_a_symlink() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let canon = root.path().canonicalize().unwrap();
    let ffm_dir = root.path().join(".ffm");
    fs::create_dir_all(&ffm_dir).unwrap();
    let target = root.path().join("real.json");
    fs::write(
        &target,
        json!({"good": canon.display().to_string()}).to_string(),
    )
    .unwrap();
    std::os::unix::fs::symlink(&target, ffm_dir.join("bookmarks.json")).unwrap();

    let server = FfmServer::with_config(canon, false, false);
    let del_err = server
        .delete_bookmark(Parameters(BookmarkParams {
            name: "good".into(),
            path: None,
        }))
        .unwrap_err();
    drop(server);
    assert_eq!(del_err.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
}
mod storage;
