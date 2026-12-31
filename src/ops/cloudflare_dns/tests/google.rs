//! Search Console always requires review and never replaces an existing TXT.
use super::*;
#[test]
fn google_txt_is_scoped_to_the_zone_and_requires_confirmation() {
    let mut panel = CloudflareDnsPanel::new();
    google(&mut panel);
    assert_eq!(panel.status, "Select a zone first");

    panel.set_zones(zones()).unwrap();
    google(&mut panel);
    review(&mut panel);
    let View::Edit(form) = &mut panel.view else {
        panic!("missing form")
    };
    let field = form.field;
    form.step(true);
    assert_eq!(form.field, field);
    form.content = "google-site-verification=test_Abc-123".into();
    review(&mut panel);
    let View::Confirm(_, change) = &panel.view else {
        panic!("missing confirmation")
    };
    assert!(change
        .lines()
        .iter()
        .any(|line| line.contains("example.com (TXT)")));
    assert!(panel.busy.is_none());
}

#[test]
fn google_txt_rejects_duplicate_and_missing_zone() {
    let mut panel = CloudflareDnsPanel::new();
    google(&mut panel);
    assert_eq!(panel.status, "Select a zone first");

    panel.set_zones(zones()).unwrap();
    google(&mut panel);
    let View::Edit(form) = &mut panel.view else {
        panic!("missing form")
    };
    let field = form.field;
    form.step(true);
    assert_eq!(form.field, field);
    form.content = "google-site-verification=test_Abc-123".into();

    let mut dup = record("example.com", "\"google-site-verification=test_Abc-123\"");
    dup.kind = "TXT".to_owned();
    panel.records = vec![dup];
    review(&mut panel);
    assert!(panel.status.contains("already exists"));
}
