//! Purpose: the drive menu's plugin rows — `NetBox` sessions and the process list — and a local drive turning a `NetBox` panel back into files.

use super::*;

/// The `NetBox` row turns the dialog's own side into the sessions panel; the
/// Process list row opens the Task list, which the closing menu must not
/// take down with it.
#[test]
fn the_netbox_row_opens_the_sessions_panel_on_its_side() {
    let temp = TempDir::new().expect("temp dir");
    let mut app = crate::test_support::netbox::app_in(temp.path());
    let status = select_drive(&mut app, PanelSide::Right, DriveEntry::NetBox);
    assert!(app.right_panel.kind.is_netbox());
    assert!(!app.left_panel.kind.is_netbox());
    assert_eq!(status.to_string(), "NetBox: 0 stored sessions");
}

/// The row opens the one task list Ctrl+W opens, on the installed host: no
/// `ps` runs, and closing the drive menu does not take the viewer down.
#[test]
fn the_process_list_row_opens_the_task_list_and_the_menu_stays_closed() {
    let temp = TempDir::new().expect("temp dir");
    let mut app = crate::test_support::netbox::app_in(temp.path());
    let host = crate::test_support::processes::FixtureHost::new(Vec::new());
    app.task_host.install(std::sync::Arc::new(host));
    open_drive_menu(&mut app, 0);
    let Overlay::DriveSelection { rows, .. } = &app.overlay else {
        panic!("the drive menu is open");
    };
    let digit = rows
        .iter()
        .find(|row| row.entry == DriveEntry::ProcessList)
        .and_then(|row| row.key)
        .expect("the process list has a digit");
    process_popup_input(&mut app, key(KeyCode::Char(digit)));
    assert!(
        matches!(app.overlay, Overlay::Tasks(_)),
        "the task list is open"
    );
}

/// Without a host the row falls back to the report, as Ctrl+W does there.
#[cfg(unix)]
#[test]
fn without_a_host_the_process_list_row_opens_the_report() {
    let temp = TempDir::new().expect("temp dir");
    let mut app = crate::test_support::netbox::app_in(temp.path());
    let status = select_drive(&mut app, PanelSide::Left, DriveEntry::ProcessList);
    assert!(matches!(status, Status::Cleared));
    let Overlay::Viewer(viewer) = &app.overlay else {
        panic!("the report is open");
    };
    assert_eq!(viewer.title(), "Task list");
}

/// A local drive picked for a panel that shows the sessions list or a host
/// puts the panel back on files first, even when the drive cannot be read.
fn assert_drive_reset(temp: &TempDir, target: PathBuf, expected: &str) {
    let panel = Panel::new(temp.path().to_path_buf()).expect("panel");
    let mut app = App::with_panels(panel.clone(), panel);
    crate::test_support::netbox::open_empty_sessions(&mut app, PanelSide::Left);
    let status = select_drive(&mut app, PanelSide::Left, DriveEntry::Local(target));
    assert!(format!("{status:?}").contains(expected), "{status:?}");
    assert_eq!(app.left_panel.kind, crate::models::PanelKind::Files);
}

#[test]
fn a_local_drive_turns_a_netbox_panel_back_into_files() {
    let temp = TempDir::new().expect("temp dir");
    assert_drive_reset(&temp, temp.path().to_path_buf(), "ChangedTo");
    assert_drive_reset(&temp, temp.path().join("missing"), "OpenFailed");
    assert_eq!(
        super::super::process_list_status(Err(std::io::Error::other("unavailable"))),
        Status::Error("unavailable".to_owned())
    );
}

#[test]
fn ftp_connect_and_connect_network_drives_rows_act_on_selected_side() {
    use crate::test_support::{EnvVarGuard, CONFIG_HOME};

    let temp = TempDir::new().expect("temp dir");
    let _home = EnvVarGuard::set(CONFIG_HOME, temp.path());
    let mut app = App::with_panels(
        Panel::new(temp.path().to_path_buf()).expect("panel"),
        Panel::new(temp.path().to_path_buf()).expect("panel"),
    );

    let status = select_drive(&mut app, PanelSide::Right, DriveEntry::FtpConnect);
    assert!(matches!(status, Status::Cleared));
    assert!(matches!(
        &app.overlay,
        Overlay::InputPrompt(prompt)
            if prompt.purpose() == &crate::models::InputPurpose::FtpConnect(PanelSide::Right)
    ));
    app.close_overlay();

    let status = select_drive(&mut app, PanelSide::Left, DriveEntry::ConnectNetworkDrives);
    assert!(
        status.to_string().contains("No network drives configured"),
        "{status:?}"
    );

    let cfg_dir = temp.path().join("ffm");
    std::fs::create_dir_all(&cfg_dir).expect("mkdir");
    std::fs::write(cfg_dir.join("ffm.yml"), "network_drives: [broken\n").expect("bad yaml");
    let status = select_drive(&mut app, PanelSide::Left, DriveEntry::ConnectNetworkDrives);
    assert!(matches!(status, Status::Error(_)), "{status:?}");
}

#[test]
fn service_drive_rows_open_jira_mcp_and_ai_overlays() {
    type OverlayCheck = fn(&Overlay) -> bool;
    let temp = TempDir::new().expect("temp dir");
    let mut app = App::with_panels(
        Panel::new(temp.path().to_path_buf()).expect("panel"),
        Panel::new(temp.path().to_path_buf()).expect("panel"),
    );
    let cases: [(DriveEntry, OverlayCheck); 3] = [
        (DriveEntry::JiraIssues, |o| matches!(o, Overlay::Jira(_))),
        (DriveEntry::McpServices, |o| {
            matches!(o, Overlay::McpServices(_))
        }),
        (DriveEntry::AiAssistant, |o| matches!(o, Overlay::Ai(_))),
    ];
    for (entry, check) in cases {
        let status = select_drive(&mut app, PanelSide::Left, entry);
        assert!(matches!(status, Status::Cleared));
        assert!(check(&app.overlay));
        app.close_overlay();
    }
}

#[test]
fn connecting_twice_reports_that_the_first_request_is_pending() {
    let mut app = App::new().unwrap();
    let first = super::super::connect_s3_profile(&mut app, PanelSide::Left, "alpha".into());
    let second = super::super::connect_s3_profile(&mut app, PanelSide::Right, "beta".into());
    assert!(matches!(first, Status::Drive(_)));
    assert!(matches!(second, Status::Error(_)));
}
