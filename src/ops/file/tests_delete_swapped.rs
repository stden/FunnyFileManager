//! Purpose: A folder swapped for a link while F8 walks its tree must never
//! lead the removal into the link's target. The hook makes the swap at the
//! exact point another process could, so no race between threads is needed.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use tempfile::TempDir;

use super::removal::remove_path;
use super::removal::test_support::{Window, BEFORE_FOLDER};

struct Installed;

impl Drop for Installed {
    fn drop(&mut self) {
        BEFORE_FOLDER.set(None);
    }
}

/// Once, when `window` is about to work in `when`, move `victim` aside and put
/// a link to `outside` in its place.
fn swap_before(window: Window, when: PathBuf, victim: PathBuf, outside: PathBuf) -> Installed {
    let pending = Mutex::new(Some((victim, outside)));
    BEFORE_FOLDER.set(Some(Arc::new(move |now: Window, folder: &Path| {
        if now != window || folder != when {
            return;
        }
        let taken = pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((victim, outside)) = taken {
            let parked = outside.with_file_name("parked");
            fs::rename(&victim, parked).expect("park the folder");
            symlink(&outside, &victim).expect("link in its place");
        }
    })));
    Installed
}

/// `tree/a/b/data.txt` to delete, and a stranger's `outside` beside it.
fn fixture(root: &Path) -> (PathBuf, PathBuf) {
    let tree = root.join("tree");
    fs::create_dir_all(tree.join("a").join("b")).expect("tree");
    fs::write(tree.join("a").join("b").join("data.txt"), b"mine").expect("write");
    let outside = root.join("outside");
    fs::create_dir(&outside).expect("outside");
    fs::write(outside.join("data.txt"), b"theirs").expect("write");
    (tree, outside)
}

fn survives(window: Window) {
    let temp = TempDir::new().expect("tempdir");
    let (tree, outside) = fixture(temp.path());
    let inner = tree.join("a").join("b");
    let _installed = swap_before(window, inner.clone(), inner, outside.clone());

    let removed = remove_path(&tree);

    assert!(
        outside.join("data.txt").exists(),
        "a stranger's file was deleted"
    );
    assert!(removed.is_err(), "the swapped folder is reported");
}

#[test]
fn a_folder_swapped_before_it_is_listed_is_not_followed() {
    survives(Window::List);
}

#[test]
fn a_folder_swapped_between_listing_and_unlinking_is_not_followed() {
    survives(Window::Unlink);
}

#[test]
fn a_parent_swapped_before_a_folder_is_removed_is_not_followed() {
    let temp = TempDir::new().expect("tempdir");
    let (tree, outside) = fixture(temp.path());
    fs::create_dir(outside.join("b")).expect("their empty folder");
    let a = tree.join("a");
    let _installed = swap_before(Window::RemoveDir, a.clone(), a, outside.clone());

    let removed = remove_path(&tree);

    assert!(
        outside.join("b").exists(),
        "a stranger's folder was removed"
    );
    assert!(removed.is_err(), "the swapped folder is reported");
}
