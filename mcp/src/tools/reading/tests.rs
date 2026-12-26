use super::*;

#[test]
fn a_zero_length_range_does_not_open_the_file() {
    assert_eq!(
        read_line_range(Path::new("absent"), 1, 0).unwrap(),
        (Vec::new(), false)
    );
}

#[test]
fn a_non_zero_range_propagates_open_errors() {
    let err = read_line_range(Path::new("absent_for_read_line_range"), 1, 1).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::NotFound);
}
