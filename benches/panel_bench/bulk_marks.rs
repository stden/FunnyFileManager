//! Purpose: Measure bulk selection changes and collecting paths for file operations.

use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput};
use funny_file_manager::mask::Mask;
use funny_file_manager::models::Panel;

use super::{entry, panel, SIZES};

/// Resolve the F5/F6/F8 targets without doing any filesystem work.
pub fn bench_action_paths(c: &mut Criterion) {
    let mut group = c.benchmark_group("panel/action_paths");
    for size in SIZES {
        let mut measure = |label: &str, listing: &Panel, rows: std::ops::Range<usize>| {
            let expected = rows.map(|row| listing.path.join(entry(row).name));
            assert!(listing.action_paths().into_iter().eq(expected));
            group.bench_function(BenchmarkId::new(label, size), |b| {
                b.iter(|| black_box(listing).action_paths());
            });
        };
        let mut listing = panel(size);
        measure("cursor", &listing, 0..1);

        let last = size.saturating_sub(1);
        listing.select(Some(last));
        assert!(listing.toggle_mark_selected());
        listing.select(Some(0));
        measure("one_mark", &listing, last..size);

        listing.mark_all();
        measure("all_marked", &listing, 0..size);
    }
    group.finish();
}

pub fn bench_bulk_marks(c: &mut Criterion) {
    let empty = panel(2_048);
    let mut selected = empty.clone();
    selected.mark_all();
    assert_eq!(selected.marked.len(), 2_048);
    let mask = Mask::parse("*.txt");
    assert_eq!(selected.mark_matching(&mask, false), 2_048);
    selected.restore_marks();
    assert_eq!(selected.marked.len(), 2_048);

    let mut group = c.benchmark_group("panel/bulk_marks");
    group.throughput(Throughput::Elements(2_048));
    group.bench_function("select_all", |b| {
        b.iter_batched_ref(
            || empty.clone(),
            |panel| {
                panel.mark_all();
                black_box(panel.marked.len())
            },
            BatchSize::LargeInput,
        );
    });
    group.bench_function("remove_by_extension", |b| {
        b.iter_batched_ref(
            || selected.clone(),
            |panel| panel.mark_matching(black_box(&mask), false),
            BatchSize::LargeInput,
        );
    });
    group.finish();
}
