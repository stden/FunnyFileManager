//! Compare the first quick search on a listing with the same lookup on a built index.

use std::hint::black_box;
use std::path::PathBuf;

use criterion::{BatchSize, BenchmarkId, Criterion};
use funny_file_manager::models::Panel;

use super::{entry, SIZES};

fn listing(size: usize, stem: &str) -> Panel {
    // 37 is coprime to every size. Visit each suffix once in non-alphabetical order.
    let entries = (0..size)
        .map(|row| {
            let mut item = entry(row);
            let suffix = (row * 37) % size;
            item.name = format!("{stem}-{suffix:05}.txt");
            item
        })
        .collect();
    Panel::from_entries(PathBuf::from("/srv/x"), entries)
}

pub fn bench_search_index(c: &mut Criterion) {
    for (label, stem) in [("ascii", "Document"), ("unicode", "Документ")] {
        let mut group = c.benchmark_group(format!("panel/search_index/{label}"));
        for size in SIZES {
            // Only search the clone. Each cold iteration needs an unindexed panel.
            let cold = listing(size, stem);
            let mut warm = cold.clone();
            let prefix = format!("{}-00037", stem.to_lowercase());
            assert!(warm.find_first_matching(&prefix));
            assert_eq!(warm.selected(), Some(1));

            group.bench_function(BenchmarkId::new("cold", size), |b| {
                b.iter_batched_ref(
                    || cold.clone(),
                    |panel| panel.find_first_matching(black_box(&prefix)),
                    BatchSize::PerIteration,
                );
            });
            group.bench_function(BenchmarkId::new("warm", size), |b| {
                b.iter(|| warm.find_first_matching(black_box(&prefix)));
            });
        }
        group.finish();
    }
}
