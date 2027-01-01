use super::*;
use crate::{models::Panel, ops::dispatch::execute_command};

fn app() -> App {
    let panel = Panel::from_entries(".".into(), Vec::new());
    App::with_panels(panel.clone(), panel)
}

#[test]
fn linear_command_rejects_replay_and_headless_access() {
    let mut app = app();
    assert!(execute_command(&mut app, "linear").is_err());
    assert!(matches!(app.overlay, Overlay::None));
    app.live.web_services = Access::Network;
    app.live.terminal_mode = TerminalMode::Headless;
    assert!(execute_command(&mut app, "linear").is_err());
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn connect_from_clipboard_cannot_change_offline_or_closed_sessions() {
    let mut app = app();
    app.set_overlay(Overlay::Linear(Box::default()));
    connect_from_clipboard(&mut app);
    let Overlay::Linear(d) = &app.overlay else {
        panic!()
    };
    assert!(d.error.is_none());
    assert!(!d.is_busy());
    app.close_overlay();
    app.live.web_services = Access::Network;
    connect_from_clipboard(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn linear_without_a_configured_key_waits_for_clipboard_input() {
    let _guard =
        crate::test_support::EnvVarsGuard::set(&[("LINEAR_API_KEY", std::path::Path::new(""))]);
    let mut app = app();
    app.live.web_services = Access::Network;
    open(&mut app).unwrap();
    assert!(matches!(&app.overlay,Overlay::Linear(d) if d.error.is_none() && !d.is_busy()));
    app.close_overlay();
    publish(&mut app, &Arc::new(()), (), Err("late".into()));
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn linear_env_key_can_start_a_live_session_but_only_queues_a_read() {
    use crate::test_support::EnvVarsGuard;
    let _guard = EnvVarsGuard::set(&[("LINEAR_API_KEY", std::path::Path::new("lin_api_dummy"))]);
    let mut app = app();
    app.live.web_services = Access::Network;
    execute_command(&mut app, "linear").unwrap();
    let (generation, (), Job(Access::Network, _, Request::List(None))) = take(&mut app).unwrap()
    else {
        panic!()
    };
    publish(&mut app, &generation, (), Err("offline".into()));
    let Overlay::Linear(d) = &app.overlay else {
        panic!()
    };
    assert_eq!(d.error.as_deref(), Some("offline"));
    assert!(!d.is_busy());
}

#[test]
fn linear_live_worker_rejects_an_invalid_header_before_sending() {
    let key = Arc::new(zeroize::Zeroizing::new("bad\nheader".into()));
    let job = Job(Access::Network, key, Request::List(None));
    assert_eq!(execute(job).unwrap_err(), "Check your Linear API key");
}

#[test]
fn linear_worker_never_contacts_network_offline_or_publishes_to_new_session() {
    let mut app = app();
    assert!(take(&mut app).is_none());
    let mut d = Dialog::default();
    d.connect("lin_api_dummy".into());
    app.set_overlay(Overlay::Linear(Box::new(d)));
    let (generation, (), job) = take(&mut app).unwrap();
    let failure = fallback(&job);
    assert!(execute(job).is_err());
    app.set_overlay(Overlay::Linear(Box::default()));
    publish(&mut app, &generation, (), failure);
    let Overlay::Linear(d) = &app.overlay else {
        panic!()
    };
    assert!(d.error.is_none());
}
