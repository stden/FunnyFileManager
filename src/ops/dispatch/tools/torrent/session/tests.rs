//! Session startup failure and timeout tests.
use super::{add_with_options, session_options, AddTorrent, Duration, SessionOptions};
use crate::ops::dispatch::tools::torrent::build_engine;
use librqbit::SessionPersistenceConfig;

#[test]
fn handles_session_start_failure() {
    let temp = tempfile::tempdir().unwrap();
    let file_root = temp.path().join("not_a_dir");
    std::fs::write(&file_root, b"").unwrap();
    let eng = build_engine().unwrap();
    let opts = SessionOptions {
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(file_root),
        }),
        ..session_options()
    };
    let error = eng
        .runtime
        .block_on(add_with_options(
            &eng,
            temp.path().display().to_string(),
            AddTorrent::from_bytes(Vec::new()),
            Duration::from_secs(1),
            opts,
        ))
        .unwrap_err();
    assert_eq!(error.to_string(), "Could not start rqbit");
}

#[test]
fn handles_metadata_timeout() {
    let temp = tempfile::tempdir().unwrap();
    let eng = build_engine().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/slow.torrent", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (stream, _addr) = listener.accept().unwrap();
        std::thread::sleep(Duration::from_millis(120));
        drop(stream);
    });
    let error = eng
        .runtime
        .block_on(add_with_options(
            &eng,
            temp.path().display().to_string(),
            AddTorrent::from_url(url),
            Duration::from_millis(15),
            session_options(),
        ))
        .unwrap_err();
    server.join().unwrap();
    assert_eq!(error.to_string(), "Torrent metadata timed out");
}
