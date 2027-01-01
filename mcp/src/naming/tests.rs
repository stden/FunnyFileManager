use super::*;
use std::fs;

#[test]
fn a_fully_occupied_name_sequence_reports_failure_without_overwriting() {
    let root = tempfile::tempdir().unwrap();
    let original = root.path().join("file.txt");
    fs::write(&original, b"original").unwrap();
    // NTFS caps hard links per inode at 1023; shard across 11 seed inodes.
    let seeds: Vec<PathBuf> = (0..11)
        .map(|slot| {
            let seed = root.path().join(format!(".seed_{slot}"));
            fs::write(&seed, b"x").unwrap();
            seed
        })
        .collect();
    for index in 1usize..=9999 {
        fs::hard_link(
            &seeds[index / 1000],
            root.path().join(format!("file_{index}.txt")),
        )
        .unwrap();
    }
    let error = unique_destination(root.path(), "file.txt").unwrap_err();
    assert!(error.contains("after 9999 attempts"));
    assert_eq!(fs::read(original).unwrap(), b"original");
}

#[test]
fn unique_destination_skips_occupied_runs_for_extended_and_extensionless_names() {
    let root = tempfile::tempdir().unwrap();
    let seed = root.path().join("report.csv");
    fs::write(&seed, b"1").unwrap();
    fs::hard_link(&seed, root.path().join("report_013.csv")).unwrap();
    fs::hard_link(&seed, root.path().join("report_draft.csv")).unwrap();
    for index in 1..=12 {
        fs::hard_link(&seed, root.path().join(format!("report_{index}.csv"))).unwrap();
    }
    assert_eq!(
        unique_destination(root.path(), "report.csv").unwrap(),
        root.path().join("report_13.csv")
    );

    let plain = root.path().join("README");
    fs::write(&plain, b"1").unwrap();
    for index in 1..=6 {
        fs::hard_link(&plain, root.path().join(format!("README_{index}"))).unwrap();
    }
    assert_eq!(
        unique_destination(root.path(), "README").unwrap(),
        root.path().join("README_7")
    );

    let mut counters = OccupiedCounters::new();
    counters.mark(usize::MAX);
    assert!(counters.is_free(1));
}

#[test]
fn join_child_rejects_nul_bytes_and_unique_destination_checks_slots() {
    let root = tempfile::tempdir().unwrap();
    let err = join_child(root.path(), "bad\0name.txt").unwrap_err();
    assert!(err.contains("NUL"));
    assert_eq!(
        slot_state(&root.path().join("missing.txt")),
        Ok(SlotState::Free)
    );
    let taken = root.path().join("taken.txt");
    fs::write(&taken, b"x").unwrap();
    assert_eq!(slot_state(&taken), Ok(SlotState::Occupied));
}

#[test]
fn a_name_the_filesystem_cannot_inspect_is_an_error_not_a_free_slot() {
    let root = tempfile::tempdir().unwrap();
    let name = if cfg!(windows) {
        "a|b".to_owned()
    } else {
        "a".repeat(300)
    };
    let error = unique_destination(root.path(), &name).unwrap_err();
    assert!(error.starts_with("cannot inspect"), "{error}");
}

/// Names differing only by case share one file on Windows, which the counter scan cannot see.
#[cfg(windows)]
#[test]
fn a_counter_taken_under_another_case_is_skipped() {
    let root = tempfile::tempdir().unwrap();
    for name in ["file", "file_1", "file_2", "file_3", "file_4", "FILE_5"] {
        fs::write(root.path().join(format!("{name}.txt")), b"x").unwrap();
    }
    assert_eq!(
        unique_destination(root.path(), "file.txt").unwrap(),
        root.path().join("file_6.txt")
    );
}

#[test]
fn counter_parser_ignores_entries_with_mismatched_extension_or_missing_dot() {
    let root = tempfile::tempdir().unwrap();
    let seed = root.path().join("report.txt");
    fs::write(&seed, b"1").unwrap();
    for n in 1..=4 {
        fs::hard_link(&seed, root.path().join(format!("report_{n}.txt"))).unwrap();
    }
    fs::hard_link(&seed, root.path().join("report_5txt")).unwrap();
    fs::hard_link(&seed, root.path().join("report_5.log")).unwrap();
    assert_eq!(
        unique_destination(root.path(), "report.txt").unwrap(),
        root.path().join("report_5.txt")
    );
}

#[test]
fn snapshot_probe_skips_slots_taken_on_disk_even_when_bitset_says_free() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("report_1.txt"), b"x").unwrap();
    let occupied = OccupiedCounters::new();
    let template = NameTemplate::split("report.txt");
    let chosen = probe_from_counters(root.path(), "report.txt", template, 1..=2, &occupied);
    assert_eq!(chosen.unwrap(), root.path().join("report_2.txt"));
}
