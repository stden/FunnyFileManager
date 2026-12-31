use super::*;

#[test]
fn an_unreadable_source_folder_is_reported_and_its_copy_is_preserved() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("file");
    fs::write(&source, b"source").unwrap();
    let mut first = None;
    remove_contents(&source, root.path(), &mut first);
    let kept = first.unwrap();
    assert_eq!(kept.path, source);
    assert_eq!(kept.reason.kind(), io::ErrorKind::NotADirectory);
    assert_eq!(fs::read(source).unwrap(), b"source");
}

#[test]
fn enumeration_errors_do_not_stop_removal_of_entries_already_copied() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let copy = root.path().join("copy");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&copy).unwrap();
    fs::write(source.join("file"), b"safe").unwrap();
    fs::write(copy.join("file"), b"safe").unwrap();
    let entry = fs::read_dir(&source).unwrap().next().unwrap();
    let entries = [Err(io::ErrorKind::PermissionDenied.into()), entry];
    let mut first = None;
    remove_entries(&source, &copy, entries, &mut first);
    let kept = first.unwrap();
    assert_eq!(kept.path, source);
    assert_eq!(kept.reason.kind(), io::ErrorKind::PermissionDenied);
    assert!(!source.join("file").exists());
    assert_eq!(fs::read(copy.join("file")).unwrap(), b"safe");
}

#[test]
fn a_copy_of_another_length_does_not_hold_the_source() {
    let root = tempfile::tempdir().unwrap();
    let (source, copy) = (root.path().join("source"), root.path().join("copy"));
    fs::write(&source, b"longer").unwrap();
    fs::write(&copy, b"short").unwrap();
    assert!(holds(&copy, &source).is_err());
}

#[test]
fn a_link_is_held_only_by_a_link_to_the_same_target() {
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    #[cfg(windows)]
    use std::os::windows::fs::symlink_file as symlink;
    let root = tempfile::tempdir().unwrap();
    let path = |name: &str| root.path().join(name);
    #[cfg(windows)]
    if let Err(err) = symlink("target", path("source")) {
        if err.raw_os_error() == Some(1314) {
            return;
        }
        panic!("unexpected symlink error: {err}");
    }
    #[cfg(unix)]
    symlink("target", path("source")).unwrap();
    symlink("target", path("same")).unwrap();
    symlink("elsewhere", path("other")).unwrap();
    assert!(holds(&path("same"), &path("source")).is_ok());
    assert!(holds(&path("other"), &path("source")).is_err());
}

#[test]
fn a_folder_never_has_the_same_bytes_as_a_file() {
    let root = tempfile::tempdir().unwrap();
    let (file, dir) = (root.path().join("file"), root.path().join("dir"));
    fs::write(&file, b"hello").unwrap();
    fs::create_dir(&dir).unwrap();
    let compared = same_bytes(&file, &dir);
    // Unix opens a folder and compares lengths; Windows refuses to open it.
    #[cfg(unix)]
    assert!(!compared.unwrap());
    #[cfg(windows)]
    assert_eq!(
        compared.unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
}

#[test]
fn holds_and_same_bytes_propagate_missing_and_mismatched_entries() {
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let p = |name: &str| root.path().join(name);
    assert!(holds(&p("missing_copy"), &p("missing_src")).is_err());
    fs::create_dir(p("dir")).unwrap();
    assert!(holds(&p("missing_copy"), &p("dir")).is_err());
    fs::write(p("file"), b"hello").unwrap();
    assert!(holds(&p("missing_copy"), &p("file")).is_err());
    assert!(regular(&p("missing")).is_err());
    assert!(same_bytes(&p("missing"), &p("file")).is_err());
    assert!(same_bytes(&p("file"), &p("missing")).is_err());
    #[cfg(unix)]
    {
        symlink("target", p("link")).unwrap();
        assert!(holds(&p("file"), &p("link")).is_err());
        assert!(holds(&p("missing_copy"), &p("link")).is_err());
        assert!(holds(&p("link"), &p("file")).is_err());
        let dir_len = usize::try_from(fs::metadata(p("dir")).unwrap().len()).unwrap_or(0);
        if dir_len <= 64 * 1024 {
            let sized = p("sized");
            fs::write(&sized, vec![b'a'; dir_len]).unwrap();
            assert!(same_bytes(&sized, &p("dir")).is_err());
        }
    }
}
