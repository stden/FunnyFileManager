use super::*;
mod keys;
use crate::{
    clipboard::ClipboardBackend,
    models::services::linear::{Access, Issue, Reply, Request},
    models::Panel,
};
use crossterm::event::KeyEvent;

struct Fake;
impl ClipboardBackend for Fake {
    fn get_native(&mut self) -> Result<String, String> {
        Ok("lin_api_dummy".into())
    }
    fn set_native(&mut self, _: &str) -> Result<(), String> {
        Err("Clipboard is read-only".into())
    }
    fn emit_osc52(&mut self, _: &str) -> Result<(), String> {
        Err("No terminal in tests".into())
    }
}

fn key(app: &mut App, code: KeyCode) {
    assert!(crate::popup::process_popup_input(
        app,
        KeyEvent::new(code, KeyModifiers::NONE)
    ));
}

fn dialog(app: &mut App) -> &mut Dialog {
    let Overlay::Linear(d) = &mut app.overlay else {
        panic!()
    };
    d
}

fn app() -> App {
    let panel = Panel::from_entries(".".into(), Vec::new());
    let mut app = App::with_panels(panel.clone(), panel);
    app.live.web_services = Access::Network;
    app.set_overlay(Overlay::Linear(Box::default()));
    key(&mut app, KeyCode::F(8));
    assert!(dialog(&mut app).error.is_some());
    app.clipboard.install(Box::new(Fake));
    key(&mut app, KeyCode::F(8));
    assert_eq!(dialog(&mut app).take().unwrap().1, Request::List(None));
    let issue = Issue {
        id: "1".into(),
        identifier: "T-1".into(),
        title: "One".into(),
        description: "a\nb".into(),
        state: "Open".into(),
        assignee: String::new(),
    };
    dialog(&mut app).finish(Ok(Reply::List {
        issues: vec![issue],
        next: Some("cursor".into()),
    }));
    app
}

#[test]
fn linear_clipboard_connection_then_edit_and_submit_only_changed_fields() {
    use KeyCode::*;
    let mut a = app();
    for code in [Enter, Down, F(4), Tab, Enter] {
        key(&mut a, code);
    }
    crate::popup::paste_text(&mut a, "new\ntext");
    key(&mut a, F(2));
    key(&mut a, F(2));
    assert_eq!(
        dialog(&mut a).take().unwrap().1,
        Request::Update {
            id: "1".into(),
            title: None,
            description: Some("a\nb\nnew\ntext".into())
        }
    );
    key(&mut a, Esc);
    assert!(dialog(&mut a).is_busy());
    dialog(&mut a).finish(Err("failed".into()));
    assert!(matches!(dialog(&mut a).mode, Mode::Edit { .. }));
    key(&mut a, Esc);
    key(&mut a, Esc);
    assert!(matches!(a.overlay, Overlay::None));
}

#[test]
fn linear_edit_protects_against_pasting_the_personal_key_as_issue_text() {
    let mut a = app();
    key(&mut a, KeyCode::F(4));
    crate::popup::paste_text(&mut a, "lin_api_dummy");
    assert!(dialog(&mut a).error.is_some());
    key(&mut a, KeyCode::F(2));
    assert!(!dialog(&mut a).is_busy());
    assert_eq!(dialog(&mut a).issues.first().unwrap().title, "One");
}

#[test]
fn linear_cancel_and_paging_do_not_write() {
    use KeyCode::*;
    let mut a = app();
    for code in [Down, Up, F(3), Esc, F(4), Char('x'), Esc, F(6)] {
        key(&mut a, code);
    }
    assert_eq!(
        dialog(&mut a).take().unwrap().1,
        Request::List(Some("cursor".into()))
    );
    key(&mut a, Esc);
    assert!(matches!(a.overlay, Overlay::None));
}
