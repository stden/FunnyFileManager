//! Purpose: Keep `win_foss` actions inert in the wrong mode and report failed exports.

use super::*;

fn confirm_answer(app: &App) -> Option<Confirm> {
    match current_mode(app) {
        Some(WinFossMode::ConfirmInstall { answer, .. }) => Some(answer),
        _ => None,
    }
}

#[test]
fn actions_without_an_open_dialog_change_nothing() {
    let (_temp, mut app) = fixture();
    let status = app.status_text();
    rescan_with(&mut app, || vec![app_record("Zoom Workplace")]);
    back_to_list(&mut app);
    toggle_confirm(&mut app);
    answer_confirm(&mut app, Confirm::Yes);
    confirm_install_with(&mut app, |_| panic!("nothing was confirmed"));
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.status_text(), status);
}

#[test]
fn list_actions_are_ignored_on_the_detail_screen() {
    let (_temp, mut app) = fixture();
    open_with(
        &mut app,
        vec![app_record("Microsoft Edge"), app_record("WinRAR")],
    );
    open_detail(&mut app);
    let status = app.status_text();
    move_cursor(&mut app, RowMotion::Next);
    cycle_filter(&mut app);
    open_detail(&mut app);
    toggle_confirm(&mut app);
    answer_confirm(&mut app, Confirm::Yes);
    confirm_install_with(&mut app, |_| panic!("nothing was confirmed"));
    assert_eq!(current_mode(&app), Some(WinFossMode::Detail));
    let dialog = dialog_ref(&app).expect("dialog");
    assert_eq!(dialog.cursor.index(), 0);
    assert_eq!(dialog.filter.label(), "Replaceable");
    assert_eq!(app.status_text(), status);
}

#[test]
fn an_empty_inventory_has_no_details_to_open() {
    let (_temp, mut app) = fixture();
    open_with(&mut app, Vec::new());
    open_detail(&mut app);
    assert_eq!(current_mode(&app), Some(WinFossMode::List));
}

#[test]
fn requesting_an_install_again_keeps_the_chosen_answer() {
    let (_temp, mut app) = fixture();
    open_with(&mut app, vec![app_record("Microsoft Edge")]);
    request_install(&mut app);
    toggle_confirm(&mut app);
    request_install(&mut app);
    assert_eq!(confirm_answer(&app), Some(Confirm::Yes));
}

#[test]
fn a_failed_export_reports_an_error_and_keeps_the_dialog_open() {
    let (temp, mut app) = fixture();
    let missing = temp.path().join("missing");
    app.get_active_panel().path.clone_from(&missing);
    open_with(&mut app, vec![app_record("Microsoft Edge")]);
    export_report(&mut app);
    assert!(matches!(app.status, Status::Error(_)));
    assert_eq!(current_mode(&app), Some(WinFossMode::List));
    assert!(!missing.exists());
}
