use super::*;
use KeyCode::*;

#[test]
fn linear_reload_page_back_and_reconnect_on_error() {
    let mut a = app();
    key(&mut a, F(6));
    let _job = dialog(&mut a).take().unwrap();
    dialog(&mut a).finish(Ok(Reply::List {
        issues: Vec::new(),
        next: None,
    }));
    key(&mut a, F(7));
    assert_eq!(dialog(&mut a).take().unwrap().1, Request::List(None));
    dialog(&mut a).finish(Err("offline".into()));
    key(&mut a, F(5));
    assert_eq!(
        dialog(&mut a).take().unwrap().1,
        Request::List(Some("cursor".into()))
    );
    dialog(&mut a).finish(Err("retry".into()));
    key(&mut a, F(8));
    assert_eq!(dialog(&mut a).take().unwrap().1, Request::List(None));
    key(&mut a, Esc);
    assert!(matches!(a.overlay, Overlay::None));
}

#[test]
fn linear_edits_title_and_description_without_copying_an_api_key() {
    let mut a = app();
    key(&mut a, Char('x'));
    key(&mut a, Enter);
    key(&mut a, Char('x'));
    key(&mut a, F(4));
    paste(&mut a, " title");
    for code in [Tab, Char('!'), BackTab] {
        key(&mut a, code);
    }
    process(&mut a, Char('v'), KeyModifiers::CONTROL);
    assert!(dialog(&mut a).error.is_some());
    key(&mut a, F(2));
    paste(&mut a, "ignored while saving");
    assert_eq!(
        dialog(&mut a).take().unwrap().1,
        Request::Update {
            id: "1".into(),
            title: Some("One title".into()),
            description: Some("a\nb!".into())
        }
    );
}

#[test]
fn failed_clipboard_read_leaves_current_edit_intact() {
    let mut a = app();
    key(&mut a, F(4));
    a.clipboard = crate::models::ClipboardSlot::default();
    process(&mut a, Insert, KeyModifiers::SHIFT);
    assert_eq!(active(&mut a.overlay).unwrap().text(), "One");
    assert!(!dialog(&mut a).is_busy());
}

#[test]
fn linear_ignores_stale_keys_when_modal_or_edit_fields_are_closed() {
    let mut a = app();
    assert!(active(&mut a.overlay).is_none());
    paste(&mut a, "unused");
    edit(&mut a, Enter, KeyModifiers::NONE, false);
    key(&mut a, Esc);
    process(&mut a, Esc, KeyModifiers::NONE);
    process(&mut a, F(4), KeyModifiers::NONE);
    edit(&mut a, F(2), KeyModifiers::NONE, false);
    paste(&mut a, "unused");
    assert!(active(&mut a.overlay).is_none());
    assert!(matches!(a.overlay, Overlay::None));
    a.set_overlay(Overlay::Linear(Box::default()));
    key(&mut a, Enter);
    assert!(!dialog(&mut a).is_busy());
}
