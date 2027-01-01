use super::*;
use std::fs;

#[test]
fn bounded_view_keeps_blank_lines_and_counts_past_the_window() {
    let slice = bounded::slice_lines("skip\r\n\r\nkeep\r\ntail", 1, 2);
    assert_eq!(slice.content, "\nkeep");
    assert_eq!(slice.lines_returned, 2);
    assert_eq!(slice.total_lines, 4);
}

#[test]
fn bounded_view_empty_windows_still_report_the_file_length() {
    for (offset, limit) in [(0, 0), (2, 1), (usize::MAX, usize::MAX)] {
        let slice = bounded::slice_lines("one\ntwo\n", offset, limit);
        assert_eq!(slice.content, "");
        assert_eq!(slice.lines_returned, 0);
        assert_eq!(slice.total_lines, 2);
    }
}

#[test]
fn bounded_view_counts_utf8_bytes_and_reads_only_one_extra_byte() {
    let mut input = "é€tail".as_bytes();
    let error = bounded::read_bounded_utf8(&mut input, 2).unwrap_err();
    assert!(error.message.contains("file too large"));
    assert_eq!(input, b"\x82\xactail");
    assert_eq!(bounded::read_bounded_utf8("é".as_bytes(), 2).unwrap(), "é");
}

#[test]
fn bounded_view_rejects_incomplete_utf8_within_limit() {
    let error = bounded::read_bounded_utf8(b"a\xc3".as_slice(), 2).unwrap_err();
    assert!(error.message.contains("not valid UTF-8"));
}

#[test]
fn bounded_view_propagates_read_failure_after_partial_data() {
    use std::io::{self, Read};

    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("stream failed"))
        }
    }

    let input = b"partial".as_slice().chain(Broken);
    let error = bounded::read_bounded_utf8(input, 16).unwrap_err();
    assert_eq!(error.message, "stream failed");
}

#[test]
fn a_zero_length_range_does_not_open_the_file() {
    assert_eq!(
        read_line_range(Path::new("absent"), 1, 0).unwrap(),
        bounded::LineWindow {
            lines: Vec::new(),
            end: bounded::ReadEnd::MoreAvailable,
        }
    );
}

#[test]
fn bounded_view_reader_stops_at_limit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.txt");
    fs::write(&path, b"0123456789").unwrap();
    assert_eq!(
        bounded::read_bounded_utf8(fs::File::open(&path).unwrap(), 10).unwrap(),
        "0123456789"
    );
    let err = bounded::read_bounded_utf8(fs::File::open(&path).unwrap(), 5).unwrap_err();
    assert!(err.message.contains("file too large"), "{}", err.message);
}

#[test]
fn a_non_zero_range_propagates_open_errors() {
    let err = read_line_range(Path::new("absent_for_read_line_range"), 1, 1).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::NotFound);
}

#[cfg(unix)]
#[test]
fn viewing_a_fifo_is_refused_instead_of_blocking_forever() {
    use std::sync::mpsc;
    let root = tempfile::tempdir().unwrap();
    let fifo = root.path().join("pipe");
    assert!(std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let server = FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    let params = serde_json::from_value(serde_json::json!({"path": fifo})).unwrap();
    let (answer, received) = mpsc::channel();
    let viewer = std::thread::spawn(move || answer.send(server.view_file(Parameters(params))));
    // A deadline is the only way to observe the defect: it is a call that never returns.
    let outcome = received.recv_timeout(std::time::Duration::from_secs(10));
    if outcome.is_err() {
        // Give the blocked reader a writer so that the thread can finish.
        drop(fs::OpenOptions::new().write(true).open(&fifo).unwrap());
    }
    drop(viewer.join().unwrap());
    let error = outcome.expect("view_file blocked on a FIFO").unwrap_err();
    assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
}

#[test]
fn only_a_regular_file_may_be_viewed() {
    let root = tempfile::tempdir().unwrap();
    let folder = fs::metadata(root.path()).unwrap();
    assert!(require_regular(&folder).is_err());

    let server = FfmServer::with_config(
        root.path().canonicalize().unwrap(),
        crate::WriteAccess::ReadWrite,
        crate::KdbxAccess::Disabled,
    );
    let params = serde_json::from_value(serde_json::json!({"path": "missing.txt"})).unwrap();
    assert_eq!(
        server.view_file(Parameters(params)).unwrap_err().code,
        rmcp::model::ErrorCode::INTERNAL_ERROR
    );
    drop(server);
}
