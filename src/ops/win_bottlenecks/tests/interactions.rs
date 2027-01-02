//! Purpose: Check routing, dialog state guards and confirmed outcomes without making system changes.
use super::*;

#[cfg(windows)]
#[test]
fn opening_scanner_leaves_live_probes_to_the_event_loop() {
    let mut app = test_app();
    open(&mut app).unwrap();
    assert_eq!(dialog_mut(&mut app).unwrap().findings, []);
    assert!(app.status_text().contains("Scanning"));
}

#[cfg(windows)]
#[test]
fn confirmed_fix_is_queued_exactly_once_and_cannot_be_replaced_by_a_scan() {
    let mut app = test_app();
    open_with(&mut app, sample_findings(), Elevation::Standard);
    request_fix(&mut app);
    answer_confirm(&mut app, Confirm::Yes);
    let queued = BottleneckMode::Queued(Work::Apply);
    assert_eq!(dialog_mut(&mut app).unwrap().mode, queued);
    request_fix(&mut app);
    rescan(&mut app);
    confirm_fix(&mut app);
    assert_eq!(dialog_mut(&mut app).unwrap().mode, queued);
}

#[test]
fn command_and_menu_open_the_same_platform_view() {
    let mut app = test_app();
    crate::ops::dispatch::execute_command(&mut app, "winbottlenecks").unwrap();
    check_platform_view(&app);
    app.close_overlay();
    crate::ops::menu::execute(&mut app, crate::menu::MenuCommand::WindowsBottlenecks);
    check_platform_view(&app);
}

fn check_platform_view(app: &App) {
    #[cfg(windows)]
    assert!(matches!(app.overlay, Overlay::WinBottlenecks(_)));
    #[cfg(not(windows))]
    assert!(matches!(
        app.status,
        Status::WindowsOnly {
            tool: "bottlenecks"
        }
    ));
}

fn must_not_run(_: BottleneckId) -> io::Result<()> {
    panic!("cannot run an unconfirmed fix")
}

#[test]
fn closed_dialog_ignores_fixes_selection_navigation_and_refresh() {
    let mut app = test_app();
    rescan_with(&mut app, sample_findings);
    select_issues(&mut app);
    request_fix(&mut app);
    space_checked(&mut app);
    move_focus(&mut app, FocusDirection::Forward);
    toggle_and_advance(&mut app);
    toggle_confirm(&mut app);
    dismiss_confirm(&mut app);
    confirm_fix_with(&mut app, must_not_run, sample_findings);
    answer_confirm(&mut app, Confirm::No);
    assert_eq!(current_state(&app), None);
}

#[test]
fn list_and_confirmation_ignore_each_others_actions() {
    let mut app = test_app();
    open_with(&mut app, sample_findings(), Elevation::Standard);
    toggle_confirm(&mut app);
    answer_confirm(&mut app, Confirm::No);
    confirm_fix_with(&mut app, must_not_run, sample_findings);
    request_fix(&mut app);
    let initial = current_state(&app);
    space_checked(&mut app);
    toggle_and_advance(&mut app);
    move_focus(&mut app, FocusDirection::Forward);
    assert_eq!(current_state(&app), initial);
    confirm_fix_with(&mut app, must_not_run, sample_findings);
    assert_eq!(dialog_mut(&mut app).unwrap().mode, BottleneckMode::List);
    let dialog = dialog_mut(&mut app).unwrap();
    dialog.field = BottleneckField::Item(usize::MAX);
    dialog.toggle_focused();
    assert_eq!(dialog.checked_ids().len(), 2);
}

#[test]
fn repeated_fix_request_preserves_the_confirmation_answer() {
    let mut app = test_app();
    open_with(&mut app, sample_findings(), Elevation::Standard);
    request_fix(&mut app);
    toggle_confirm(&mut app);
    request_fix(&mut app);
    assert_eq!(
        dialog_mut(&mut app).unwrap().mode,
        BottleneckMode::Confirm {
            answer: Confirm::Yes
        }
    );
}

#[test]
fn confirmed_batch_reports_success_or_the_first_failure_without_an_admin_hint() {
    let mut app = test_app();
    open_with(&mut app, sample_findings(), Elevation::Administrator);
    request_fix(&mut app);
    toggle_confirm(&mut app);
    confirm_fix_with(&mut app, |_| Ok(()), sample_findings);
    assert_eq!(app.status_text(), "Fixed 3 bottleneck(s)");
    select_issues(&mut app);
    request_fix(&mut app);
    toggle_confirm(&mut app);
    confirm_fix_with(
        &mut app,
        |id| Err(io::Error::other(id.title().to_owned())),
        sample_findings,
    );
    assert_eq!(
        app.status_text(),
        format!(
            "Fixed 0, 3 failed: {}",
            BottleneckId::PowerThrottling.title()
        )
    );
}

#[test]
fn confirmed_cleanup_only_affects_the_supplied_temp_folder_then_rescans() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("stale");
    std::fs::write(&file, b"trash").unwrap();
    let stale = std::time::SystemTime::now() - std::time::Duration::from_hours(48);
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(stale))
        .unwrap();
    let mut app = test_app();
    open_with(
        &mut app,
        vec![sample_findings().remove(1)],
        Elevation::Standard,
    );
    request_fix(&mut app);
    toggle_confirm(&mut app);
    apply::confirm_with_tools(
        &mut app,
        &|_, _| panic!("unexpected command"),
        dir.path(),
        Vec::new,
    );
    assert!(!file.exists());
    assert_eq!(app.status_text(), "Fixed 1 bottleneck(s)");
    assert_eq!(dialog_mut(&mut app).unwrap().findings, []);
}
