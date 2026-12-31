//! Purpose: Cover bookmark storage and read/write error paths.

use super::*;
use std::path::Path;

#[test]
fn get_and_list_bookmarks_surface_storage_errors_when_file_is_a_directory() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let canon = root.path().canonicalize().unwrap();
    fs::create_dir_all(root.path().join(".ffm/bookmarks.json")).unwrap();

    let server = FfmServer::with_config(
        canon,
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    assert_eq!(
        server
            .get_bookmark(Parameters(BookmarkParams {
                name: "x".into(),
                path: None,
            }))
            .unwrap_err()
            .code,
        rmcp::model::ErrorCode::INTERNAL_ERROR
    );
    assert_eq!(
        server.list_bookmarks().unwrap_err().code,
        rmcp::model::ErrorCode::INTERNAL_ERROR
    );
    drop(server);
}

#[test]
fn save_and_create_bookmark_file_reject_file_parent_and_missing_folder() {
    let root = tempfile::tempdir().unwrap();
    let _home = HomeEnvGuard::point_at(&root);
    let blocker = root.path().join(".ffm");
    fs::write(&blocker, b"not a directory").unwrap();
    assert!(save_bookmarks(&serde_json::Map::new()).is_err());

    let missing_parent = root.path().join("no_such_dir/bookmarks.json");
    assert!(write_new_bookmark_file(&missing_parent, b"{}").is_err());
    assert!(write_new_bookmark_file(Path::new(""), b"{}").is_err());
    assert!(write_new_bookmark_file(Path::new("/"), b"{}").is_err());
}

#[test]
fn load_and_modify_handle_absent_home_directory() {
    let lock = HOME_ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let prev_home = std::env::var_os("HOME");
    let prev_user = std::env::var_os("USERPROFILE");
    std::env::remove_var("HOME");
    std::env::remove_var("USERPROFILE");
    let loaded = load_bookmarks();
    let modified = modify(|_| Ok(()));
    match prev_home {
        Some(v) => std::env::set_var("HOME", v),
        None => std::env::remove_var("HOME"),
    }
    match prev_user {
        Some(v) => std::env::set_var("USERPROFILE", v),
        None => std::env::remove_var("USERPROFILE"),
    }
    drop(lock);
    assert!(loaded.unwrap().is_empty());
    assert_eq!(
        modified.unwrap_err().code,
        rmcp::model::ErrorCode::INTERNAL_ERROR
    );
}
