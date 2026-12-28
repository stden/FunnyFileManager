use super::*;
use crate::models::remote_work::FileLocation;

#[test]
fn a_malformed_open_result_reports_an_error_without_opening_an_editor() {
    let (_dir, mut app, link, _) = host();
    completion::apply(
        &mut app,
        request(&link),
        Ok(RemoteOutcome::Opened {
            source: FileLocation::Local(std::path::PathBuf::new()),
            bytes: b"text".to_vec(),
            edit: true,
        }),
    );
    assert!(!app.overlay.is_active());
    assert!(matches!(app.status, Status::Error(_)));

    app.set_overlay(crate::models::Overlay::Help);
    completion::apply(
        &mut app,
        request(&link),
        Ok(RemoteOutcome::Opened {
            source: FileLocation::Local(std::path::PathBuf::new()),
            bytes: b"text".to_vec(),
            edit: false,
        }),
    );
    assert!(matches!(app.overlay, crate::models::Overlay::Help));
}

#[test]
fn refreshing_deleted_local_panels_recovers_to_an_existing_parent() {
    let directory = tempfile::TempDir::new().expect("temporary directory");
    let mut app = crate::test_support::netbox::app_in(directory.path());
    std::fs::remove_dir(directory.path()).expect("remove empty panel directory");
    completion::refresh(&mut app);
    assert!(app.left_panel.path.is_dir());
    assert!(app.right_panel.path.is_dir());
    assert_ne!(app.left_panel.path, directory.path());
    assert!(app.remote_requests.is_idle());
}

#[test]
fn a_partial_move_refreshes_panels_and_shows_where_the_copy_is() {
    let (_dir, mut app, link, _) = host();
    completion::apply(
        &mut app,
        request(&link),
        Err(RemoteError::MoveIncomplete {
            destination: "/copied".to_owned(),
            source: "/original".to_owned(),
            reason: Box::new(RemoteError::Failed("the source file changed while copying")),
        }),
    );

    assert!(matches!(app.status, Status::Error(_)));
    assert!(app.status_text().contains("copied to /copied"));
    assert!(matches!(
        app.remote_requests.take().expect("refresh queued").task,
        RemoteTask::Refresh(_)
    ));
}

#[test]
fn s3_connect_error_reports_status_without_opening_login() {
    let mut app = App::new().expect("app");
    let request = RemoteRequest {
        id: 1,
        target: RemoteTarget::S3Connect {
            side: PanelSide::Left,
            profile: "prod".into(),
        },
        task: RemoteTask::ConnectS3 {
            profile: "prod".into(),
        },
    };
    completion::apply(
        &mut app,
        request,
        Err(RemoteError::Failed("S3 auth failed")),
    );
    assert!(!app.is_overlay_active());
    assert!(app.status_text().contains("S3 auth failed"));
}

#[test]
fn s3_connect_listed_opens_remote_panel_with_s3_prefix() {
    let mut app = App::new().expect("app");
    let link = RemoteLink::new(Box::new(crate::remote::fake::FakeRemoteFs::default()));
    let request = RemoteRequest {
        id: 1,
        target: RemoteTarget::S3Connect {
            side: PanelSide::Left,
            profile: "prod".into(),
        },
        task: RemoteTask::ConnectS3 {
            profile: "prod".into(),
        },
    };
    let listed = RemoteOutcome::Listed {
        link,
        path: RemotePath::root(),
        entries: vec![],
    };
    completion::apply(&mut app, request, Ok(listed));
    assert!(matches!(app.left_panel.kind, PanelKind::Remote(_)));
    assert!(app.status_text().contains("S3: s3:prod:/"));
}

#[test]
fn refreshing_while_an_operation_is_pending_reports_that_it_is_busy() {
    let (_dir, mut app, _link, _path) = host();
    completion::refresh(&mut app);
    assert!(!app.remote_requests.is_idle());
    completion::refresh(&mut app);
    assert_eq!(
        app.status,
        Status::Error("NetBox: a remote operation is already running".to_owned())
    );
}
