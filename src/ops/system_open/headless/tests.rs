//! Purpose: Association launchers are verified without opening desktop programs.

use super::*;

#[test]
fn association_without_a_private_host_never_launches_a_desktop_program() {
    assert!(!headless::installed());
    let error = open(Path::new("never-open-this-file.txt")).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotConnected);
    let edit_error = edit(Path::new("never-edit-this-image.png")).unwrap_err();
    assert_eq!(edit_error.kind(), io::ErrorKind::NotConnected);
}

#[test]
fn association_command_keeps_the_selected_path_literal() {
    let root = tempfile::TempDir::new().unwrap();
    let path = root.path().join("two words' document.txt");
    for cmd in [command(&path), edit_command(&path)] {
        let arguments: Vec<_> = cmd
            .get_args()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect();
        #[cfg(windows)]
        assert!(!arguments.last().unwrap().contains("document.txt"));
        #[cfg(not(windows))]
        assert_eq!(arguments.last().unwrap().as_str(), path.to_string_lossy());
    }
}

#[test]
fn association_result_reports_launcher_failure_without_running_it() {
    let root = tempfile::TempDir::new().unwrap();
    let path = root.path().join("document.txt");
    let error = open_with(&path, |_| {
        Ok(headless::ExternalOutcome {
            code: 9,
            output: Vec::new(),
        })
    })
    .unwrap_err();
    assert!(error.to_string().contains("code 9"));
    assert!(open_with(&path, |_| Ok(headless::ExternalOutcome {
        code: 0,
        output: Vec::new()
    }))
    .is_ok());

    let edit_error = edit_with(&path, |_| {
        Ok(headless::ExternalOutcome {
            code: 5,
            output: Vec::new(),
        })
    })
    .unwrap_err();
    assert!(edit_error.to_string().contains("code 5"));
    assert!(edit_with(&path, |_| Ok(headless::ExternalOutcome {
        code: 0,
        output: Vec::new()
    }))
    .is_ok());
}

/// `PowerShell` ends a single-quoted string at U+2018..U+201B as well as at
/// `'`, so no path may be spliced into the script text at all.
#[test]
fn the_windows_launcher_never_puts_the_path_into_its_script() {
    for name in [
        "a\u{2019}; Remove-Item x; \u{2018}.txt",
        "it's \u{201a}\u{201b}.txt",
    ] {
        let path = Path::new(name);
        for edit in [false, true] {
            let cmd = powershell_command(path, edit);
            let script = cmd.get_args().last().unwrap().to_str().unwrap();
            assert!(
                !script.contains(".txt") && !script.contains("Remove-Item"),
                "{script}"
            );
            assert!(cmd
                .get_envs()
                .any(|(_, value)| value == Some(path.as_os_str())));
        }
    }
}
