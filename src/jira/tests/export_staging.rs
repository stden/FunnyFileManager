//! Purpose: A snapshot that cannot be written leaves no staging folder behind.

use std::ffi::OsString;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

use super::super::export::{export_snapshot_at, SnapshotStamp};
use crate::values::jira::JiraUser;

/// Export under `date_stamp`, expecting a failure, and name what is left in `parent`.
fn left_by_failed_export(output: &Path, date_stamp: &str, parent: &Path) -> Vec<OsString> {
    let user = JiraUser {
        name: "alice".into(),
        ..JiraUser::default()
    };
    let stamp = SnapshotStamp {
        date_stamp,
        time_stamp: "101500",
        exported_at: "2026-11-22T10:15:00+02:00",
    };

    let exported = export_snapshot_at(output, "https://jira.test", &user, &[], 0, "x", &stamp);

    assert!(exported.is_err(), "the export was meant to fail");
    std::fs::read_dir(parent)
        .expect("exports folder")
        .map(|entry| entry.expect("entry").file_name())
        .collect()
}

#[test]
fn snapshot_that_cannot_be_published_leaves_no_staging_folder() {
    let temp = tempfile::TempDir::new().expect("temp");
    let exports = temp.path().join("jira_exports");

    // The files are written to `.no/such.tmp`; its rename to `no/such` fails
    // because only the staging folder's own parent was created.
    let left = left_by_failed_export(temp.path(), "no/such", &exports.join(".no"));

    assert_eq!(left, Vec::<OsString>::new());
}

/// A folder whose path leaves room for the staging folder's name but not for
/// the files inside it, so the kernel itself refuses the write.
#[cfg(unix)]
fn folder_with_too_long_a_path(root: &Path, staging: &str) -> PathBuf {
    let longest = usize::try_from(libc::PATH_MAX).expect("positive limit") - 1;
    let wanted = longest - "/jira_exports/".len() - staging.len();
    let mut folder = root.to_path_buf();
    while folder.as_os_str().len() + 2 <= wanted {
        let missing = wanted - folder.as_os_str().len() - 1;
        // Never leave a single byte, which would fit only a separator.
        let name = if missing > 200 { 100 } else { missing.min(120) };
        folder.push("d".repeat(name));
    }
    folder
}

#[cfg(unix)]
#[test]
fn failed_snapshot_leaves_no_staging_folder() {
    let temp = tempfile::TempDir::new().expect("temp");
    // The kernel counts the path after following links, such as macOS's `/var`.
    let real = temp.path().canonicalize().expect("real path");
    let output = folder_with_too_long_a_path(&real, ".2026-11-22.tmp");

    let left = left_by_failed_export(&output, "2026-11-22", &output.join("jira_exports"));

    assert_eq!(left, Vec::<OsString>::new());
}
