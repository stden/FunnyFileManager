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
    let server = FfmServer::with_config(root.path().canonicalize().unwrap(), false, false);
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

    let server = FfmServer::with_config(root.path().canonicalize().unwrap(), false, false);
    let params = serde_json::from_value(serde_json::json!({"path": "missing.txt"})).unwrap();
    assert_eq!(
        server.view_file(Parameters(params)).unwrap_err().code,
        rmcp::model::ErrorCode::INTERNAL_ERROR
    );
    drop(server);
}
