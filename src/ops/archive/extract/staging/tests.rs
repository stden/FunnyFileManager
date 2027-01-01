//! Purpose: The staging folder is checked for links and clashing destination links before anything moves.

use std::{fs, io::ErrorKind};

use tempfile::TempDir;

use super::{existing, plain_tree, settle, settle_with, Partial};

mod portable;

#[test]
fn a_partial_report_returns_an_error_if_its_destination_rejects_the_header() {
    use std::fmt;

    struct RejectWrites;

    impl fmt::Write for RejectWrites {
        fn write_str(&mut self, _text: &str) -> fmt::Result {
            Err(fmt::Error)
        }
    }

    let partial = Partial {
        published: Vec::new(),
        error: ErrorKind::PermissionDenied.into(),
    };

    assert_eq!(
        fmt::write(&mut RejectWrites, format_args!("{partial}")),
        Err(fmt::Error)
    );
}

#[test]
fn settle_reports_a_missing_staging_directory() {
    let temp = TempDir::new().expect("temp");
    let destination = temp.path().join("destination");
    fs::create_dir(&destination).expect("destination");
    let existing = destination.join("existing.txt");
    fs::write(&existing, b"untouched").expect("existing file");

    let error = settle(&temp.path().join("missing"), &destination)
        .expect_err("the staging directory is gone");

    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert_eq!(fs::read(existing).expect("existing file"), b"untouched");
}

#[test]
fn settle_keeps_staged_files_if_the_destination_disappears() {
    let temp = TempDir::new().expect("temp");
    let staging = temp.path().join("staging");
    fs::create_dir(&staging).expect("staging");
    let file = staging.join("file.txt");
    fs::write(&file, b"staged").expect("staged file");
    let destination = temp.path().join("missing");

    let error = settle(&staging, &destination).expect_err("the destination directory is gone");

    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert_eq!(fs::read(file).expect("staged file"), b"staged");
}

#[test]
fn a_destination_entry_that_appears_during_the_merge_is_kept() {
    let staging = TempDir::new().expect("staging");
    let destination = TempDir::new().expect("destination");
    for name in ["one", "two"] {
        fs::write(staging.path().join(name), b"archive file").expect("member");
    }

    let error = settle_with(staging.path(), destination.path(), |source, target| {
        fs::rename(source, target)?;
        let next = if source.ends_with("one") {
            "two"
        } else {
            "one"
        };
        fs::write(destination.path().join(next), b"new destination contents")
    })
    .expect_err("new conflict");

    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    let partial = error.get_ref().unwrap().downcast_ref::<Partial>().unwrap();
    assert_eq!(partial.published().len(), 1);
    assert!(partial.to_string().contains("already exists"));
    let kept = fs::read_dir(staging.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name();
    assert_eq!(
        fs::read(destination.path().join(kept)).unwrap(),
        b"new destination contents"
    );
}

#[test]
fn a_link_unpacked_into_the_staging_folder_is_refused() {
    let temp = TempDir::new().expect("temp");
    let target = temp.path().join("real");
    fs::create_dir_all(&target).expect("target");
    let staged = TempDir::new().expect("staged");
    let docs = staged.path().join("docs");
    fs::create_dir_all(&docs).expect("docs");
    fs::write(docs.join("a.txt"), "a").expect("file");
    crate::test_support::make_dir_link(&target, &docs.join("etc")).expect("link");

    let error = plain_tree(staged.path()).expect_err("a link");
    assert!(error.to_string().contains("etc"), "{error}");
}

#[test]
fn settle_merges_staged_directory_and_refuses_destination_link_clash() {
    let staging = TempDir::new().expect("staging");
    let dest = TempDir::new().expect("dest");
    let staged_sub = staging.path().join("sub");
    fs::create_dir_all(&staged_sub).expect("staged sub");
    fs::write(staged_sub.join("file.txt"), "hello").expect("file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&staged_sub, fs::Permissions::from_mode(0o555)).expect("chmod");
    }
    let dest_sub = dest.path().join("sub");
    fs::create_dir_all(&dest_sub).expect("dest sub");
    settle(staging.path(), dest.path()).expect("settle merges folders");
    assert_eq!(
        fs::read_to_string(dest_sub.join("file.txt")).expect("read"),
        "hello"
    );

    let staging2 = TempDir::new().expect("staging2");
    fs::write(staging2.path().join("linked"), "x").expect("staged file");
    let dest2 = TempDir::new().expect("dest2");
    crate::test_support::make_dir_link(dest.path(), &dest2.path().join("linked")).expect("link");
    let err = settle(staging2.path(), dest2.path()).expect_err("link clash");
    assert!(err.to_string().contains("is a link"), "{err}");
    assert!(existing(std::path::Path::new("bad\0name")).is_err());
    #[cfg(unix)]
    super::ensure_owner_rwx(&dest.path().join("missing"));
}

/// Owner rights are given back to staged folders only: a file standing where
/// a folder was keeps its mode, and nothing can be looked up below it.
#[cfg(unix)]
#[test]
fn a_staging_path_replaced_by_a_file_is_not_given_directory_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let temp = TempDir::new().expect("directory");
    let file = temp.path().join("replaced");
    fs::write(&file, b"kept").expect("file");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o400)).expect("permissions");

    super::ensure_owner_rwx(&file);

    assert_eq!(
        fs::metadata(&file).expect("file").permissions().mode() & 0o777,
        0o400
    );
    assert_eq!(
        existing(&file.join("child"))
            .expect_err("not a directory")
            .kind(),
        ErrorKind::NotADirectory
    );
}
