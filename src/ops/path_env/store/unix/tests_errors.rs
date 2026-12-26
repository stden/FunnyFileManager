//! Purpose: Exercise error handling in Unix PATH persistence.

use super::*;
use tempfile::TempDir;

#[test]
fn unknown_env_variable_and_parentless_path_are_rejected() {
    let temp = TempDir::new().expect("temp");
    let path = temp.path().join("profile");
    fs::write(&path, "export PATH=/bin\n").expect("fixture");
    let snapshot = read_at(&path, Format::Profile, "/bin").expect("snapshot");

    let err = write_expanded_at(
        &path,
        Format::Profile,
        &snapshot,
        "$FFM_DEFINITELY_UNKNOWN_VAR_999/bin",
    )
    .expect_err("unknown variable must fail");
    assert!(err.to_string().contains("Unknown PATH variable"), "{err}");

    let err = replace_file(Path::new("/"), "", 0o644).expect_err("root has no parent");
    assert!(err.to_string().contains("no parent"), "{err}");
}

#[test]
fn reading_an_unfinished_managed_path_block_reports_the_profile_error() {
    let temp = TempDir::new().expect("temp");
    let profile = temp.path().join(".profile");
    fs::write(&profile, format!("{START}\nPATH='/bin'\n")).expect("profile");

    let error = read_at(&profile, Format::Profile, "/usr/bin")
        .expect_err("an unfinished block must be repaired");

    assert!(error.to_string().contains("Incomplete FFM PATH block"));
}

#[test]
fn failed_backup_preserves_the_original_profile() {
    let temp = TempDir::new().expect("temp");
    let profile = temp.path().join(".profile");
    let original = "export PATH=/bin\n";
    fs::write(&profile, original).expect("profile");
    let backup = profile.with_extension("ffm-path.bak");
    fs::create_dir(&backup).expect("directory occupying the backup path");
    let snapshot = read_at(&profile, Format::Profile, "/bin").expect("snapshot");

    let error = write_at(&profile, Format::Profile, &snapshot, "/opt/bin")
        .expect_err("creating the backup must fail");

    assert_eq!(error.kind(), io::ErrorKind::IsADirectory);
    assert_eq!(fs::read_to_string(&profile).expect("profile"), original);
    assert!(backup.is_dir());
}

#[test]
fn unrepresentable_environment_path_leaves_the_file_intact() {
    let temp = TempDir::new().expect("temp");
    let path = temp.path().join("environment");
    let original = "PATH=\"/bin\"\n";
    fs::write(&path, original).expect("environment");
    let snapshot = read_at(&path, Format::Environment, "").expect("snapshot");

    let error = write_at(&path, Format::Environment, &snapshot, "/opt/a\"b")
        .expect_err("the path contains an unsupported quote");

    assert!(error.to_string().contains("cannot be represented"));
    assert_eq!(fs::read_to_string(&path).expect("environment"), original);
    assert!(!path.with_extension("ffm-path.bak").exists());
}
