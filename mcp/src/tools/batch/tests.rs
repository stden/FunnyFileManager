use super::*;

fn params(paths: &[&str], destination: Option<&str>) -> Parameters<BatchParams> {
    Parameters(BatchParams {
        paths: paths.iter().map(ToString::to_string).collect(),
        destination: destination.map(str::to_owned),
        recursive: true,
        dry_run: false,
    })
}

#[test]
fn empty_batches_create_the_destination_and_missing_destination_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let server = FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    server.batch_copy(params(&[], Some("copied"))).unwrap();
    server.batch_move(params(&[], Some("moved"))).unwrap();
    assert!(root.path().join("copied").is_dir());
    assert!(root.path().join("moved").is_dir());
    assert_eq!(
        server.batch_copy(params(&[], None)).unwrap_err().message,
        "destination is required"
    );
    assert!(server
        .batch_copy(params(&[], Some("")))
        .unwrap_err()
        .message
        .contains("must not be empty"));
    drop(server);
}

#[test]
fn destinations_outside_the_server_root_are_refused_before_creation() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let destination = outside.path().join("must-not-exist");
    let server = FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    let error = server
        .batch_copy(params(&[], Some(&destination.to_string_lossy())))
        .unwrap_err();
    assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
    assert!(!destination.exists());
    drop(server);
}

#[test]
fn batch_mutations_refuse_the_server_root_and_keep_it_intact() {
    let root = tempfile::tempdir().unwrap();
    let server = FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    let deleted = server.batch_delete(params(&["."], None)).unwrap();
    let moved = server
        .batch_move(params(&["."], Some("elsewhere")))
        .unwrap();
    for result in [&deleted, &moved] {
        let value = crate::tests::tool_json(result);
        assert_eq!(value["total_errors"], 1);
        assert_eq!(
            value["errors"][0]["error"],
            "cannot delete or move root directory"
        );
    }
    assert!(root.path().is_dir());
    drop(server);
}

#[test]
fn batch_copy_refuses_directories_when_recursive_is_false() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("folder")).unwrap();
    fs::write(root.path().join("folder/inner.txt"), b"x").unwrap();
    fs::write(root.path().join("file.txt"), b"y").unwrap();
    let server = FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    let res = server
        .batch_copy(Parameters(BatchParams {
            paths: vec!["folder".into(), "file.txt".into()],
            destination: Some("out".into()),
            recursive: false,
            dry_run: false,
        }))
        .unwrap();
    let val = crate::tests::tool_json(&res);
    assert_eq!(val["total_copied"], 1);
    assert_eq!(val["total_errors"], 1);
    assert!(!root.path().join("out/folder").exists());
    assert!(root.path().join("out/file.txt").is_file());
    drop(server);
}

#[test]
fn batch_dry_run_copy_validates_without_mutating_in_readonly_mode() {
    let root = tempfile::tempdir().unwrap();
    let base = root.path().canonicalize().unwrap();
    fs::write(base.join("a.txt"), b"hello").unwrap();
    fs::write(base.join("b.txt"), b"ok").unwrap();
    fs::create_dir_all(base.join("full_dir")).unwrap();
    fs::create_dir_all(base.join("taken_dest")).unwrap();
    fs::write(base.join("taken_dest/a.txt"), b"taken").unwrap();
    let ro = FfmServer::with_config(
        base.clone(),
        crate::WriteAccess::ReadOnly,
        crate::KdbxAccess::Disabled,
    );
    let cp = ro
        .batch_copy(Parameters(BatchParams {
            paths: vec!["a.txt".into(), "b.txt".into(), "full_dir".into()],
            destination: Some("taken_dest".into()),
            recursive: false,
            dry_run: true,
        }))
        .unwrap();
    drop(ro);
    let cp_val = crate::tests::tool_json(&cp);
    assert_eq!(cp_val["dry_run"], true);
    assert_eq!(cp_val["total_copied"], 1);
    assert_eq!(cp_val["total_errors"], 2);
    assert_eq!(fs::read(base.join("taken_dest/a.txt")).unwrap(), b"taken");
}

#[test]
fn batch_dry_run_move_validates_without_mutating_in_readonly_mode() {
    let root = tempfile::tempdir().unwrap();
    let base = root.path().canonicalize().unwrap();
    fs::write(base.join("a.txt"), b"hello").unwrap();
    let ro = FfmServer::with_config(
        base.clone(),
        crate::WriteAccess::ReadOnly,
        crate::KdbxAccess::Disabled,
    );
    let mv = ro
        .batch_move(Parameters(BatchParams {
            paths: vec![".".into(), "a.txt".into()],
            destination: Some("new_dest".into()),
            recursive: true,
            dry_run: true,
        }))
        .unwrap();
    drop(ro);
    let mv_val = crate::tests::tool_json(&mv);
    assert_eq!(mv_val["dry_run"], true);
    assert_eq!(mv_val["total_moved"], 1);
    assert_eq!(mv_val["total_errors"], 1);
    assert!(!base.join("new_dest").exists());
    assert!(base.join("a.txt").exists());
}

#[test]
fn batch_dry_run_delete_validates_without_mutating_in_readonly_mode() {
    let root = tempfile::tempdir().unwrap();
    let base = root.path().canonicalize().unwrap();
    fs::write(base.join("a.txt"), b"hello").unwrap();
    fs::create_dir_all(base.join("full_dir")).unwrap();
    fs::write(base.join("full_dir/x.txt"), b"x").unwrap();

    let ro = FfmServer::with_config(
        base.clone(),
        crate::WriteAccess::ReadOnly,
        crate::KdbxAccess::Disabled,
    );
    let del = ro
        .batch_delete(Parameters(BatchParams {
            paths: vec!["a.txt".into(), "full_dir".into(), ".".into()],
            destination: None,
            recursive: false,
            dry_run: true,
        }))
        .unwrap();
    drop(ro);

    let del_val = crate::tests::tool_json(&del);
    assert_eq!(del_val["dry_run"], true);
    assert_eq!(del_val["total_deleted"], 1);
    assert_eq!(del_val["total_errors"], 2);
    assert!(base.join("a.txt").exists());
}
