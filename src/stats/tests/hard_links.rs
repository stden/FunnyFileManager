//! Unit tests: a file with several names takes its space once.

use super::*;

#[test]
fn a_hard_linked_file_is_sized_once() {
    let dir = tree(&[("a/data.bin", 300), ("note.txt", 7)]);
    let data = dir.path().join("a/data.bin");
    fs::hard_link(&data, dir.path().join("a/again.bin")).expect("link");
    fs::create_dir(dir.path().join("b")).expect("folder");
    fs::hard_link(&data, dir.path().join("b/elsewhere.bin")).expect("link");

    let stats = analyse_within(dir.path(), Budget::new(100, None));
    assert_eq!(stats.total.bytes(), 307, "{stats:?}");
    assert_eq!(stats.files, 4, "names are still counted");

    let measured = measure_entries(dir.path(), &mut Budget::new(100, None)).expect("listed");
    let total: u64 = measured.iter().map(|entry| entry.bytes).sum();
    assert_eq!(total, 307, "{measured:?}");

    // Hard links directly in the measured folder share an inode: only the first counts its bytes.
    let flat = tree(&[("first.bin", 120)]);
    fs::hard_link(
        flat.path().join("first.bin"),
        flat.path().join("second.bin"),
    )
    .expect("link");
    let entries = measure_entries(flat.path(), &mut Budget::new(10, None)).expect("listed");
    let flat_total: u64 = entries.iter().map(|entry| entry.bytes).sum();
    assert_eq!(flat_total, 120, "{entries:?}");
}
