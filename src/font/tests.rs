//! Unit tests for `Host::External` font preview and save status strings.
use super::Host;

#[test]
fn external_host_reports_terminal_controlled_messages() {
    let external = Host::External;
    assert_eq!(
        external.preview(None).unwrap(),
        "Using the terminal font. Shift+F9 saves it."
    );
    assert_eq!(
        external.preview(Some(16)).unwrap(),
        "This terminal controls its own font. Shift+F9 saves the preference."
    );
    assert_eq!(
        external.saved(Some(16)).unwrap(),
        Some("Saved. This terminal controls its own font.")
    );
    assert_eq!(external.saved(None).unwrap(), None);
}
