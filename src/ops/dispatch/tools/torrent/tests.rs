//! Local torrent source validation.
use super::*;

#[test]
fn test_control_requests_without_a_session_report_an_error_without_network() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let cell = OnceLock::new();
    let initial = run_in(&cell, root, Tool::Torrents, None).unwrap();
    assert!(initial.join("\n").contains("torrent add"));
    let rt = engine(&cell).unwrap();
    for action in [Tool::Pause(9), Tool::Resume(9)] {
        let job = submit(rt, root, action, None).unwrap();
        let error = rt.runtime.block_on(job).unwrap().unwrap_err();
        assert_eq!(error.to_string(), "No active session");
    }
    let report = run_in(&cell, root, Tool::Torrents, None)
        .unwrap()
        .join("\n");
    assert!(report.contains("Pending requests: 0"));
    assert!(submit(rt, root, Tool::Debug, None).is_err());
    let magnet = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789";
    let error = submit(rt, root, Tool::Add(magnet.into()), None).unwrap_err();
    assert_eq!(error.to_string(), "Missing destination");
}

#[cfg(unix)]
#[test]
fn submit_rejects_non_utf8_destination() {
    use std::os::unix::ffi::OsStrExt;
    let temp = tempfile::tempdir().unwrap();
    let cell = OnceLock::new();
    let rt = engine(&cell).unwrap();
    let magnet = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789";
    let non_utf8 = Path::new(std::ffi::OsStr::from_bytes(b"/\xff"));
    assert!(submit(rt, temp.path(), Tool::Add(magnet.into()), Some(non_utf8)).is_err());
}

fn minimal_torrent_bytes() -> Vec<u8> {
    let mut bytes =
        b"d8:announce0:4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces20:".to_vec();
    bytes.extend_from_slice(&[
        0x11, 0xf6, 0xad, 0x8e, 0xc5, 0x2a, 0x29, 0x84, 0xab, 0xaa, 0xfd, 0x7c, 0x3b, 0x51, 0x65,
        0x03, 0x78, 0x5c, 0x20, 0x72,
    ]);
    bytes.extend_from_slice(b"ee");
    bytes
}

fn wait_for_idle(cell: &OnceLock<Arc<Engine>>, root: &Path) -> String {
    for _ in 0..100 {
        let out = run_in(cell, root, Tool::Torrents, None).unwrap().join("\n");
        if out.contains("Pending requests: 0") {
            return out;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("pending torrent job did not finish")
}

#[test]
fn adds_torrent_snapshots_controls_and_reports_errors() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::write(root.join("ok.torrent"), minimal_torrent_bytes()).unwrap();
    std::fs::write(root.join("bad.torrent"), b"d4:infodee").unwrap();
    let cell = OnceLock::new();
    let added = run_in(&cell, root, Tool::Add("ok.torrent".into()), Some(root)).unwrap();
    assert!(added.iter().any(|l| l.contains("Download folder:")));
    let out = wait_for_idle(&cell, root);
    assert!(out.contains("Managing torrent #0"), "{out}");
    assert!(out.contains("#0 a |"), "{out}");
    for cmd in [Tool::Pause(0), Tool::Resume(0), Tool::Pause(999)] {
        run_in(&cell, root, cmd, None).unwrap();
        drop(wait_for_idle(&cell, root));
    }
    run_in(&cell, root, Tool::Add("bad.torrent".into()), Some(root)).unwrap();
    let err_out = wait_for_idle(&cell, root);
    assert!(err_out.contains("Cannot add torrent"), "{err_out}");
}

#[test]
fn handles_queue_limits_and_poison() {
    let temp = tempfile::tempdir().unwrap();
    let cell = OnceLock::new();
    let eng2 = Arc::clone(engine(&cell).unwrap());
    let handles: Vec<_> = std::iter::repeat_with(|| {
        eng2.runtime.spawn(async {
            tokio::time::sleep(Duration::from_millis(80)).await;
            Ok("ok".to_owned())
        })
    })
    .take(8)
    .collect();
    *eng2.pending.lock().unwrap() = handles;
    assert!(run_in(&cell, temp.path(), Tool::Torrents, None)
        .unwrap()
        .join("\n")
        .contains("Pending requests: 8"));
    assert!(run_in(&cell, temp.path(), Tool::Pause(0), None).is_err());
    drop(wait_for_idle(&cell, temp.path()));

    let poisoned_cell = OnceLock::new();
    let p_eng = Arc::clone(engine(&poisoned_cell).unwrap());
    drop(
        std::thread::spawn(move || {
            let _g = p_eng.pending.lock().unwrap();
            panic!("poison");
        })
        .join(),
    );
    assert!(run_in(&poisoned_cell, temp.path(), Tool::Torrents, None).is_err());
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

#[cfg(windows)]
#[test]
fn submit_rejects_an_unpaired_surrogate_before_starting_the_download() {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join(OsString::from_wide(&[0xD800]));
    let magnet = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789";
    let rt = build_engine().unwrap();
    let err = submit(&rt, temp.path(), Tool::Add(magnet.into()), Some(&dest)).unwrap_err();
    assert_eq!(err.to_string(), "Expected UTF-8 destination");
}
