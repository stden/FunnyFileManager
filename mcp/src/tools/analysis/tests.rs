use super::*;

#[test]
fn recent_entries_skips_files_without_modification_time() {
    let files = [CollectedFile {
        path: std::path::PathBuf::from("no_mtime.txt"),
        name: "no_mtime.txt".into(),
        relative: "no_mtime.txt".into(),
        size: 10,
        modified: None,
    }];
    assert!(recent_entries(&files, SystemTime::UNIX_EPOCH, 10).is_empty());
}
