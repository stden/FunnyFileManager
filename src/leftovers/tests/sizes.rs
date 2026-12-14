//! Purpose: Check how a leftover's bytes are counted and how a byte count is shown to people.

use super::write_file;
use crate::leftovers::size::{human_size, size_of};

#[test]
fn size_of_a_file_is_its_length_and_a_directory_sums_its_files() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let file = write_file(root, "run.profraw", "1234567");
    write_file(root, "cache/a.pyc", "12345");
    write_file(root, "cache/sub/b.pyc", "123");

    assert_eq!(size_of(&file).expect("size"), 7);
    assert_eq!(size_of(&root.join("cache")).expect("size"), 8);
}

#[cfg(unix)]
#[test]
fn size_of_a_symlink_is_its_own_length_not_the_target_tree() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let outside = write_file(root, "outside/big.bin", "0123456789")
        .parent()
        .expect("dir")
        .to_path_buf();
    let link = root.join("link");
    std::os::unix::fs::symlink(&outside, &link).expect("symlink");

    let own_length = std::fs::symlink_metadata(&link).expect("metadata").len();
    assert_eq!(size_of(&link).expect("size"), own_length);
}

#[test]
fn human_size_steps_up_by_1024_and_rounds_down() {
    let cases = [
        (0, "0.0 B"),
        (1023, "1023.0 B"),
        (1536, "1.5 KiB"),
        (3 * 1024 * 1024 * 1024, "3.0 GiB"),
        (2 * 1024 * 1024 * 1024 * 1024, "2.0 TiB"),
        (5 * 1024 * 1024 * 1024 * 1024 * 1024, "5120.0 TiB"),
    ];
    for (bytes, expected) in cases {
        assert_eq!(human_size(bytes), expected, "bytes={bytes}");
    }
}
