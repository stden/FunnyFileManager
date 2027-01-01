use super::*;

#[test]
fn linear_rejects_unrelated_clipboard_content_without_queueing_a_request() {
    let mut d = Dialog::default();
    for text in [
        "",
        "not-a-key",
        "lin_api_",
        "lin_api_key\r\nsecond",
        &"x".repeat(1025),
    ] {
        d.connect(text.into());
        assert!(d.error.is_some());
        assert!(!d.is_busy());
        assert!(d.take().is_none());
    }
}

fn issue() -> Issue {
    Issue {
        id: "id".into(),
        identifier: "A-1".into(),
        title: "Original".into(),
        description: "first\nsecond".into(),
        assignee: String::new(),
        state: "Open".into(),
    }
}

fn connected() -> Dialog {
    let mut d = Dialog::default();
    d.connect("lin_api_dummy".into());
    assert!(d.is_busy());
    assert!(matches!(d.take().unwrap().1, Request::List(None)));
    assert!(d.take().is_none());
    d.finish(Ok(Reply::List {
        issues: vec![issue()],
        next: Some("cursor".into()),
    }));
    d
}

#[test]
fn linear_duplicate_poll_does_not_discard_an_in_flight_response() {
    let mut d = connected();
    d.list(100);
    assert!(!d.is_busy());
    d.list(0);
    let _job = d.take().unwrap();
    assert!(d.take().is_none());
    assert!(d.is_busy());
    d.finish(Ok(Reply::List {
        issues: Vec::new(),
        next: None,
    }));
    d.finish(Err("late".into()));
    assert!(d.error.is_none());
    d.edit();
    d.save();
    d.list(1);
    assert!(!d.is_busy());
    assert!(d.error.is_some());
}

#[test]
fn linear_missing_issue_is_not_replaced_or_sent_under_another_id() {
    let mut d = connected();
    d.edit();
    d.issues.clear();
    d.save();
    assert!(!d.is_busy());
    d.issues.push(issue());
    let Mode::Edit { title, .. } = &mut d.mode else {
        panic!()
    };
    title.set_text("Update");
    d.save();
    assert!(d.take().is_some());
    d.issues.clear();
    d.finish(Ok(Reply::Updated(issue())));
    assert_eq!(d.issues, []);
}

#[test]
fn linear_page_change_is_committed_only_on_success() {
    let mut d = connected();
    d.list(1);
    assert_eq!(d.take().unwrap().1, Request::List(Some("cursor".into())));
    d.finish(Err("offline".into()));
    assert_eq!(d.page, 0);
    assert_eq!(d.issues, [issue()]);
    d.list(1);
    assert!(d.take().is_some());
    d.finish(Ok(Reply::List {
        issues: vec![],
        next: None,
    }));
    assert_eq!(d.page, 1);
    d.list(0);
    assert_eq!(d.take().unwrap().1, Request::List(None));
}

#[test]
fn linear_unchanged_or_blank_titles_do_not_trigger_writes() {
    let mut d = connected();
    d.edit();
    d.save();
    assert!(!d.is_busy());
    d.edit();
    let Mode::Edit { title, .. } = &mut d.mode else {
        panic!()
    };
    title.set_text(" ");
    d.save();
    assert!(d.error.is_some());
    assert!(!d.is_busy());
}

#[test]
fn linear_save_retains_edits_on_failure_and_preserves_unchanged_markdown() {
    let mut d = connected();
    d.edit();
    let Mode::Edit { title, .. } = &mut d.mode else {
        panic!()
    };
    title.set_text("Changed");
    d.save();
    assert_eq!(
        d.take().unwrap().1,
        Request::Update {
            id: "id".into(),
            title: Some("Changed".into()),
            description: None
        }
    );
    d.finish(Err("offline".into()));
    assert_eq!(d.issues, [issue()]);
    assert!(matches!(d.mode, Mode::Edit { .. }));
    d.save();
    assert!(d.take().is_some());
    let changed = Issue {
        title: "Changed".into(),
        ..issue()
    };
    d.finish(Ok(Reply::Updated(changed.clone())));
    assert_eq!(d.issues, [changed]);
    assert!(d.error.is_none());
}
