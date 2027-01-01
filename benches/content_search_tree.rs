//! Purpose: Recursive Find file over a generated directory tree, without persistent app state.
//!
//! The tree is built outside measurement. Each iteration verifies the result
//! count and that the search finished without hitting a limit, so a walk that
//! stops early cannot look like an improvement.

use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use funny_file_manager::{
    models::{App, FindFile, MenuDialog, Overlay, Panel},
    ops::findfile,
    status::Status,
};
use std::{fs, hint::black_box, path::Path, time::Duration};
use tempfile::TempDir;

const TOP_DIRS: usize = 8;
const SUB_DIRS: usize = 8;
const FILES_PER_DIR: usize = 16;
const FILE_BYTES: usize = 4 * 1024;
const MASK: &str = "*.txt";
const BODY: &[u8] = b"INFO 12345 background activity\n";
const NEEDLE: &str = "FFM_TREE_BENCH_NEEDLE";
const ABSENT: &str = "FFM_TREE_BENCH_ABSENT";

const fn file_count() -> usize {
    TOP_DIRS * SUB_DIRS * FILES_PER_DIR
}

#[expect(
    clippy::expect_used,
    reason = "criterion has no error channel: an invalid file count must stop the run"
)]
fn tree_search(c: &mut Criterion) {
    let (_root, mut app) = fixture();
    let mut group = c.benchmark_group("tree_search");
    let files = u64::try_from(file_count()).expect("tree search file count fits u64");
    group.throughput(Throughput::Elements(files));
    group.bench_function("names_only", |b| {
        b.iter(|| search(black_box(&mut app), "", file_count()));
    });
    group.bench_function("text_absent", |b| {
        b.iter(|| search(black_box(&mut app), ABSENT, 0));
    });
    group.bench_function("text_one_match", |b| {
        b.iter(|| search(black_box(&mut app), NEEDLE, 1));
    });
    group.finish();
}

/// `TOP_DIRS` x `SUB_DIRS` folders, each holding `FILES_PER_DIR` text files.
/// The needle sits in the last file of the last folder, so a match is found
/// only after the walk has visited the whole tree.
#[expect(
    clippy::expect_used,
    reason = "criterion has no error channel: a failed fixture must stop the run"
)]
fn fixture() -> (TempDir, App) {
    let root = TempDir::new().expect("tree search directory");
    for top in 0..TOP_DIRS {
        for sub in 0..SUB_DIRS {
            let dir = root
                .path()
                .join(format!("d{top:02}"))
                .join(format!("s{sub:02}"));
            let holds_needle = top == TOP_DIRS - 1 && sub == SUB_DIRS - 1;
            write_folder(&dir, holds_needle);
        }
    }
    let panel = Panel::from_entries(root.path().to_owned(), Vec::new());
    let app = App::with_panels(panel.clone(), panel);
    (root, app)
}

#[expect(
    clippy::expect_used,
    reason = "criterion has no error channel: a failed fixture must stop the run"
)]
fn write_folder(dir: &Path, holds_needle: bool) {
    fs::create_dir_all(dir).expect("tree search folder");
    let body = BODY.repeat(FILE_BYTES / BODY.len());
    for file in 0..FILES_PER_DIR {
        let mut bytes = body.clone();
        if holds_needle && file == FILES_PER_DIR - 1 {
            bytes.extend_from_slice(NEEDLE.as_bytes());
        }
        fs::write(dir.join(format!("f{file:02}.txt")), bytes).expect("tree search file");
    }
}

#[expect(
    clippy::panic,
    reason = "criterion has no error channel: invalid result dialogs must stop the run"
)]
fn search(app: &mut App, containing: &str, expected: usize) {
    app.set_status(Status::KeyHints);
    let mut dialog = FindFile::default();
    dialog.mask.set_text(MASK);
    dialog.containing.set_text(containing);
    app.set_overlay(Overlay::FindFile(Box::new(dialog)));
    findfile::accept(app);
    assert_eq!(app.status, Status::KeyHints, "incomplete tree search");
    let Overlay::MenuDialog(dialog) = &app.overlay else {
        panic!("tree search did not produce a result dialog");
    };
    let MenuDialog::Choices { rows, .. } = dialog.as_ref() else {
        panic!("tree search did not produce choices");
    };
    assert_eq!(rows.len(), expected, "unexpected tree search results");
    black_box(rows);
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(10)
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1));
    targets = tree_search
}
criterion_main!(benches);
