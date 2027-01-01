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

#[cfg(windows)]
#[test]
fn terminal_profile_is_attached_only_with_valid_app_data() {
    use crate::test_support::EnvVarsGuard;
    use std::path::Path;
    let temp = tempfile::tempdir().unwrap();
    let _guard = EnvVarsGuard::set(&[
        ("WT_SESSION", Path::new("test")),
        ("LOCALAPPDATA", temp.path()),
    ]);
    assert!(matches!(
        Host::attach(None, false),
        Host::WindowsTerminal(_)
    ));
    std::env::remove_var("LOCALAPPDATA");
    assert!(matches!(Host::attach(None, false), Host::External));
}

#[cfg(windows)]
#[test]
fn classic_console_handles_preview_and_poisoned_locks() {
    use crate::platform::ConsoleFont;
    let host = Host::console(Ok(ConsoleFont::fixture()), Some(20), false);
    assert!(host.preview(None).unwrap().starts_with("Font applied"));
    let Host::Console(font) = &host else {
        panic!("expected console")
    };
    let failed = std::panic::catch_unwind(|| {
        let _guard = font.lock().unwrap();
        panic!("aborted font update")
    });
    assert!(failed.is_err());
    assert_eq!(
        host.preview(None).unwrap_err().to_string(),
        "Font unavailable"
    );

    let invalid = Host::console(Ok(ConsoleFont::fixture()), Some(7), true);
    assert!(invalid.preview(Some(8)).is_ok());
}

#[cfg(windows)]
#[test]
fn classic_console_only_shrinks_for_an_explicit_size() {
    use crate::platform::ConsoleFont;

    for size in [None, Some(10), Some(12)] {
        let (font, changes) = ConsoleFont::recording();
        let host = Host::console(Ok(font), size, false);
        assert!(matches!(host, Host::Console(_)));
        drop(host);
        assert!(changes.into_iter().next().is_none());
    }

    let (font, changes) = ConsoleFont::recording();
    let host = Host::console(Ok(font), Some(10), true);
    drop(host);
    let heights: Vec<_> = changes.into_iter().map(|font| font.dwFontSize.Y).collect();
    assert_eq!(heights, [13, 16]);
}
