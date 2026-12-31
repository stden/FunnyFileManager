use super::*;
use crate::tests::tool_json;

#[test]
fn permissions_toggles_readonly_flag_across_platforms() {
    let root = tempfile::tempdir().unwrap();
    let canon = root.path().canonicalize().unwrap();
    let file = canon.join("item.txt");
    fs::write(&file, b"content").unwrap();
    let server = FfmServer::with_config(
        canon,
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );

    for readonly in [true, false] {
        let response = server
            .permissions(Parameters(PermissionsParams {
                path: "item.txt".into(),
                mode: None,
                readonly: Some(readonly),
            }))
            .unwrap();
        assert_eq!(tool_json(&response)["readonly"], readonly);
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().readonly(),
            readonly
        );
    }
    drop(server);
}

#[test]
fn permissions_report_rejects_missing_files() {
    let root = tempfile::tempdir().unwrap();
    let canon = root.path();
    assert_eq!(
        permissions_report(&canon.join("missing.txt"))
            .unwrap_err()
            .code,
        rmcp::model::ErrorCode::INTERNAL_ERROR
    );
}

#[test]
fn permissions_surfaces_errors_for_missing_targets() {
    let root = tempfile::tempdir().unwrap();
    let canon = root.path().canonicalize().unwrap();
    let server = FfmServer::with_config(
        canon,
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    for (mode, readonly) in [(None, Some(true)), (Some("644".into()), None)] {
        assert_eq!(
            server
                .permissions(Parameters(PermissionsParams {
                    path: "missing.txt".into(),
                    mode,
                    readonly,
                }))
                .unwrap_err()
                .code,
            rmcp::model::ErrorCode::INTERNAL_ERROR
        );
    }
    drop(server);
}
