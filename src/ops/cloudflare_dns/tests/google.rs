//! Search Console always requires review and never replaces an existing TXT.
use super::*;
#[test]
fn google_txt_is_scoped_to_the_zone_and_requires_confirmation() {
    let mut panel = CloudflareDnsPanel::new();
    panel.set_zones(zones()).unwrap();
    google(&mut panel);
    review(&mut panel);
    let View::Edit(form) = &mut panel.view else {
        panic!("missing form")
    };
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
