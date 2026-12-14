//! Purpose: Unit tests for shared pure value helpers (`non_blank`, `parse_tls_verify`).

use super::*;

#[test]
fn non_blank_and_parse_tls_verify_handle_whitespace_and_flags() {
    assert_eq!(non_blank(Some("  hi ".into())), Some("hi".into()));
    assert_eq!(non_blank(Some("   ".into())), None);
    assert!(!parse_tls_verify(Some("false".into()), Some(true)));
    assert!(parse_tls_verify(Some("1".into()), Some(false)));
    assert!(!parse_tls_verify(Some("unknown".into()), Some(false)));
}

#[test]
fn unc_path_detection_handles_shares_and_local_verbatim_paths() {
    use std::path::Path;
    assert!(is_unc_path(Path::new(r"\\wsl.localhost\Ubuntu")));
    assert!(is_unc_path(Path::new(r"\\?\UNC\server\share")));
    assert!(!is_unc_path(Path::new(r"\\?\C:\work\project")));
    assert!(!is_unc_path(Path::new(r"C:\work\project")));
    assert!(!is_unc_path(Path::new("/home/user/project")));
}
