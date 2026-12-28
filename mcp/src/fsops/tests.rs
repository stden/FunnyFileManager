//! Unit tests for the guarded filesystem operations.
//!
//! Each child module covers one operation; the mode probe they share lives here.

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::path::Path;

mod copying;
mod moving;
#[cfg(unix)]
mod readonly;
mod removal;
mod replacement;

#[cfg(unix)]
fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o7777
}

#[test]
fn parent_dir_defaults_to_current_directory_for_bare_names() {
    use super::parent_dir;
    use std::path::Path;

    assert_eq!(parent_dir(Path::new("plain.txt")), Path::new("."));
    assert_eq!(parent_dir(Path::new("")), Path::new("."));
    assert_eq!(parent_dir(Path::new("/tmp/plain.txt")), Path::new("/tmp"));
}

#[test]
fn read_bounded_token_validates_missing_invalid_utf8_empty_and_bounded_files() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert!(super::read_bounded_token(&dir.path().join("missing")).is_err());

    let bad_utf8 = dir.path().join("bad.tok");
    std::fs::write(&bad_utf8, [0xff_u8, 0xfe]).unwrap();
    assert!(super::read_bounded_token(&bad_utf8)
        .unwrap_err()
        .contains("failed to read"));

    let empty = dir.path().join("empty.tok");
    std::fs::write(&empty, "  \n ").unwrap();
    assert!(super::read_bounded_token(&empty)
        .unwrap_err()
        .contains("is empty"));

    let ok = dir.path().join("good.tok");
    std::fs::write(&ok, format!("  {}\n", "a".repeat(5000))).unwrap();
    let tok = super::read_bounded_token(&ok).unwrap();
    assert_eq!(tok.len(), 4094);
}
