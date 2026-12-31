use super::*;

#[test]
fn tail_lines_propagates_missing_and_directory_errors() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing.log");
    assert_eq!(
        tail_lines(&missing, 5).unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
    assert!(tail_lines(root.path(), 5).is_err());
}
