//! Additional boundary and error paths.
use super::*;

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
    let server = FfmServer::with_config(
        canon,
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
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

    let server = FfmServer::with_config(
        canon,
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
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

    let server = FfmServer::with_config(
        canon,
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    let del_err = server
        .delete_bookmark(Parameters(BookmarkParams {
            name: "good".into(),
            path: None,
        }))
        .unwrap_err();
    drop(server);
    assert_eq!(del_err.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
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
