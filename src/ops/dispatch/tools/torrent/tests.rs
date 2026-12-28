//! Local torrent source validation.
use super::*;

#[test]
fn test_control_requests_without_a_session_report_an_error_without_network() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let initial = run(root, Tool::Torrents, None).unwrap();
    assert!(initial.join("\n").contains("torrent add"));
    let runtime = engine().unwrap();
    for action in [Tool::Pause(9), Tool::Resume(9)] {
        let job = submit(runtime, root, action, None).unwrap();
        let error = runtime.runtime.block_on(job).unwrap().unwrap_err();
        assert_eq!(error.to_string(), "No active session");
    }
    let report = run(root, Tool::Torrents, None).unwrap().join("\n");
    assert!(report.contains("Pending requests: 0"));
    assert!(submit(runtime, root, Tool::Debug, None).is_err());
    let magnet = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789";
    let error = submit(runtime, root, Tool::Add(magnet.into()), None).unwrap_err();
    assert_eq!(error.to_string(), "Missing destination");
}

#[test]
fn test_malformed_magnets_are_rejected_before_starting_a_worker() {
    let temp = tempfile::tempdir().unwrap();
    for hash in ["", "xyz", "012345678901234567890123456789012345678g"] {
        assert!(source(temp.path(), format!("magnet:?xt=urn:btih:{hash}")).is_err());
    }
    let reordered = "magnet:?dn=test&xt=urn:btih:0123456789012345678901234567890123456789";
    assert!(source(temp.path(), reordered.into()).is_ok());
}

#[test]
fn test_source_rejects_empty_invalid_and_oversized_metadata_without_network() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let path = root.join("sample.TORRENT");
    let load = || source(root, "sample.TORRENT".into());
    assert!(load().is_err());
    for data in ["", "not a dictionary", "<html>error</html>"] {
        std::fs::write(&path, data).unwrap();
        assert!(load().is_err());
    }
    std::fs::write(&path, "d4:infodee").unwrap();
    assert!(load().is_ok());
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(16 * 1024 * 1024 + 1)
        .unwrap();
    assert!(load().is_err());
    let too_long = format!("magnet:?xt=urn:btih:{}", "a".repeat(8192));
    assert!(source(root, too_long).is_err());
}
#[test]
fn only_metadata_files_and_magnets_are_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("a b.torrent"), b"d4:infodee").unwrap();
    assert!(source(root, "a b.torrent".into()).is_ok());
    assert!(source(root, "https://example.org".into()).is_err());
    assert!(source(
        root,
        "magnet:?xt=urn:btih:0123456789012345678901234567890123456789".into()
    )
    .is_ok());
    assert!(source(root, "file.txt".into()).is_err());
}
