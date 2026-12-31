//! Unit tests: the source of a move goes only after its copy is durable.

use super::witness::{Moment, FORCE_SYNC_FAILURE, MOMENTS};
use super::*;
use tempfile::TempDir;

fn observed(run: impl FnOnce() -> io::Result<()>) -> (io::Result<()>, Vec<Moment>) {
    MOMENTS.set(Some(Vec::new()));
    let outcome = run();
    (outcome, MOMENTS.take().unwrap_or_default())
}

fn tree(root: &Path) -> io::Result<()> {
    fs::create_dir_all(root.join("inner"))?;
    fs::write(root.join("a"), "a")?;
    fs::write(root.join("inner/b"), "b")
}

#[cfg(unix)]
#[test]
fn every_copied_file_and_folder_is_synced_before_anything_is_removed() -> io::Result<()> {
    let temp = TempDir::new()?;
    let (source, copy) = (temp.path().join("source"), temp.path().join("copy"));
    tree(&source)?;
    tree(&copy)?;

    let (outcome, moments) = observed(|| remove_moved(&source, &copy));
    outcome?;

    let first_removal = moments
        .iter()
        .position(|moment| matches!(moment, Moment::Removing(_)))
        .expect("the source was removed");
    let before = &moments[..first_removal];
    for name in ["a", "inner/b", "inner", ""] {
        let path = if name.is_empty() {
            copy.clone()
        } else {
            copy.join(name)
        };
        assert!(
            before.contains(&Moment::Synced(path.clone())),
            "{} was not synced before the removal: {moments:?}",
            path.display()
        );
    }
    // The folder holding the copy has its new name in it.
    assert!(before.contains(&Moment::Synced(temp.path().to_path_buf())));
    assert!(!source.exists());
    Ok(())
}

#[test]
fn a_copy_that_cannot_be_flushed_keeps_the_whole_source() -> io::Result<()> {
    let temp = TempDir::new()?;
    let (source, copy) = (temp.path().join("source"), temp.path().join("copy"));
    tree(&source)?;
    tree(&copy)?;

    FORCE_SYNC_FAILURE.set(Some("source"));
    let (outcome, moments) = observed(|| remove_moved(&source, &copy));
    FORCE_SYNC_FAILURE.set(None);

    let error = outcome.expect_err("the failure is reported");
    assert_eq!(LeftBehind::of(&error).expect("left behind").path, source);
    assert_eq!(moments, []);
    assert_eq!(fs::read_to_string(source.join("inner/b"))?, "b");
    Ok(())
}

/// What has no contents, is missing or may not be read is passed over.
#[cfg(unix)]
#[test]
fn links_missing_copies_and_unreadable_copies_do_not_stop_the_move() -> io::Result<()> {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let temp = TempDir::new()?;
    let (source, copy) = (temp.path().join("source"), temp.path().join("copy"));
    for root in [&source, &copy] {
        fs::create_dir(root)?;
        symlink("nowhere", root.join("link"))?;
        fs::write(root.join("sealed"), "s")?;
    }
    fs::set_permissions(copy.join("sealed"), fs::Permissions::from_mode(0o000))?;
    fs::write(source.join("late"), "not in the copy")?;

    let (outcome, moments) = observed(|| remove_moved(&source, &copy));

    let error = outcome.expect_err("the late file stays");
    assert_eq!(
        LeftBehind::of(&error).expect("left").path,
        source.join("late")
    );
    assert!(!moments.contains(&Moment::Synced(copy.join("link"))));
    assert!(!source.join("sealed").exists());
    Ok(())
}

#[test]
fn successful_move_records_removals_before_emptying_source() -> io::Result<()> {
    let temp = TempDir::new()?;
    let (source, copy) = (temp.path().join("source"), temp.path().join("copy"));
    tree(&source)?;
    tree(&copy)?;

    let (outcome, moments) = observed(|| remove_moved(&source, &copy));
    outcome?;

    assert!(!source.exists());
    assert!(moments
        .iter()
        .any(|moment| matches!(moment, Moment::Removing(_))));
    Ok(())
}
