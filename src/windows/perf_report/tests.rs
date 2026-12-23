//! Exercise fixed, removable and unreadable volumes without mounting Windows drives.

use super::*;
use crate::diskfree::Capacity;
use std::cell::Cell;
use std::path::Path;

thread_local! {
    static TEST_VOLUMES: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn logical_drives() -> u32 {
    if TEST_VOLUMES.get() {
        0b111
    } else {
        crate::platform::logical_drives()
    }
}

pub(super) fn drive_kind(path: &Path) -> DriveKind {
    if !TEST_VOLUMES.get() {
        return crate::diskfree::drive_kind(path);
    }
    if path == Path::new("B:\\") {
        DriveKind::Removable
    } else {
        DriveKind::Fixed
    }
}

pub(super) fn capacity(path: &Path) -> Option<Capacity> {
    if !TEST_VOLUMES.get() {
        return crate::diskfree::capacity(path);
    }
    assert_ne!(path, Path::new("B:\\"));
    (path == Path::new("C:\\")).then_some(Capacity {
        total: 15,
        available: 9,
    })
}

#[test]
fn the_report_omits_removable_and_unreadable_volumes() {
    TEST_VOLUMES.set(true);
    let result = collect_performance_report();
    TEST_VOLUMES.set(false);
    let report = result.unwrap();
    let drives: Vec<_> = report
        .lines()
        .filter(|line| line.contains(": Used:"))
        .collect();
    assert_eq!(drives, ["C: Used: 40.0% Free: 0.0 GB / 0.0 GB"]);
}
