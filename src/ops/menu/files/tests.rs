use super::*;

#[test]
fn quote_contains_the_file_name() {
    let quoted = quote(Path::new("file")).expect("quote");
    assert!(quoted.contains("file"), "{quoted}");
}

#[test]
fn quote_preserves_percent_signs_without_doubling() {
    let quoted = quote(Path::new("100% done.txt")).expect("quote");
    assert!(quoted.contains("100% done.txt"), "{quoted}");
    assert!(!quoted.contains("%%"), "{quoted}");
}

/// The shell must receive the selected name byte for byte: a name with the
/// line break cut out is some other file.
#[cfg(unix)]
#[test]
fn the_shell_receives_the_selected_name_and_no_other() {
    for name in ["a\nb.txt", "a\rb.txt", "it's $(x) {1,2}.txt"] {
        let quoted = quote(Path::new(name)).expect("quote");
        let output = std::process::Command::new("sh")
            .args(["-c", &format!("printf %s {quoted}")])
            .output()
            .expect("sh");
        assert_eq!(output.stdout, name.as_bytes(), "{quoted}");
    }
}

/// A command line is text: a name that is not Unicode cannot be written into
/// one, and the lossy spelling would name some other file.
#[cfg(unix)]
#[test]
fn a_name_that_is_not_unicode_is_refused() {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::OsStr::from_bytes(b"a\xffb.txt");
    assert!(quote(Path::new(name)).is_err());
}

#[cfg(windows)]
#[test]
fn a_name_that_is_not_unicode_is_refused() {
    use std::os::windows::ffi::OsStringExt;
    let name = std::ffi::OsString::from_wide(&[0x61, 0xd800]);
    assert!(quote(Path::new(&name)).is_err());
}
