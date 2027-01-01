//! The test opener captures the literal URL without launching a browser.

use crate::models::{services::linear::Access, App, Panel, TerminalMode};
use crate::ops::{dispatch::execute_command, system_open::take_opened};
use std::io;

fn app() -> App {
    let panel = Panel::from_entries(".".into(), Vec::new());
    drop(take_opened());
    App::with_panels(panel.clone(), panel)
}

#[test]
fn live_search_console_opens_the_google_chooser_with_the_exact_property() {
    let mut app = app();
    app.live.web_services = Access::Network;
    for verb in ["gsc", "search-console"] {
        execute_command(&mut app, verb).unwrap();
        let target = take_opened().expect("browser URL");
        let chooser = url::Url::parse(target.to_str().unwrap()).unwrap();
        assert_eq!(
            chooser.origin().ascii_serialization(),
            "https://accounts.google.com"
        );
        assert_eq!(chooser.path(), "/AccountChooser");
        let next = "https://search.google.com/search-console?resource_id=sc-domain%3Avivasan.app";
        assert_eq!(chooser.query_pairs().count(), 1);
        let (key, value) = chooser.query_pairs().next().unwrap();
        assert_eq!(key, "continue");
        assert_eq!(value, next);
        assert!(app.status_text().contains("Google Search Console"));
    }
}

#[test]
fn replay_headless_and_extra_arguments_never_open_a_browser() {
    let mut app = app();
    let error = execute_command(&mut app, "gsc").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(take_opened().is_none());
    app.live.web_services = Access::Network;
    let error = execute_command(&mut app, "gsc https://example.invalid").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert!(take_opened().is_none());
    app.live.terminal_mode = TerminalMode::Headless;
    let error = execute_command(&mut app, "search-console").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(take_opened().is_none());
}
