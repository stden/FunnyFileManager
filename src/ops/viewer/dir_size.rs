//! Purpose: Bounded-worker, cancellable F3 directory sizing.

use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc::{self, RecvTimeoutError},
    Arc,
};
use std::time::Duration;

use crate::models::{App, FileSize};
use crate::status::Status;

pub(super) const MAX_SIZE_WORKERS: usize = 8;
const CANCEL_POLL_INTERVAL: Duration = Duration::from_millis(25);

pub(super) fn measure_panel(app: &mut App) {
    measure_panel_with_cancel(app, crate::terminal::cancel_requested);
}

pub(super) fn measure_panel_with_cancel(app: &mut App, cancel: impl FnMut() -> bool) {
    let targets = app.get_active_panel().directory_targets();
    let (sizes, cancelled) = measure_targets(&targets, cancel);
    app.get_active_panel().set_directory_sizes(&sizes);
    if cancelled {
        app.set_status(Status::CommandOutput(
            "Directory size scan cancelled".to_owned(),
        ));
    }
}

pub(super) fn measure_one(app: &mut App, selected: &Path) {
    measure_one_with_cancel(app, selected, crate::terminal::cancel_requested);
}

pub(super) fn measure_one_with_cancel(
    app: &mut App,
    selected: &Path,
    cancel: impl FnMut() -> bool,
) {
    let targets = [(String::new(), selected.to_path_buf())];
    let (sizes, cancelled) = measure_targets(&targets, cancel);
    if cancelled {
        app.set_status(Status::CommandOutput(
            "Directory size scan cancelled".to_owned(),
        ));
    } else if let Some((_, size)) = sizes.first() {
        app.get_active_panel()
            .set_directory_size_at(selected, *size);
    }
}

fn worker_count(target_count: usize) -> usize {
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    cores.clamp(1, MAX_SIZE_WORKERS).min(target_count).max(1)
}

pub(super) fn measure_targets(
    targets: &[(String, PathBuf)],
    mut cancel: impl FnMut() -> bool,
) -> (Vec<(String, FileSize)>, bool) {
    if targets.is_empty() {
        return (Vec::new(), false);
    }
    let cancelled = Arc::new(AtomicBool::new(false));
    let next = AtomicUsize::new(0);
    let workers = worker_count(targets.len());
    let mut results = Vec::with_capacity(targets.len());
    std::thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();
        for _ in 0..workers {
            spawn_worker(scope, targets, &next, &cancelled, tx.clone());
        }
        drop(tx);
        collect_results(&rx, &cancelled, &mut cancel, &mut results);
    });
    (results, cancelled.load(Ordering::Relaxed))
}

fn spawn_worker<'scope, 'env>(
    scope: &'scope std::thread::Scope<'scope, 'env>,
    targets: &'env [(String, PathBuf)],
    next: &'env AtomicUsize,
    cancelled: &'env Arc<AtomicBool>,
    tx: mpsc::Sender<(String, FileSize)>,
) {
    scope.spawn(move || {
        while !cancelled.load(Ordering::Relaxed) {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some((name, path)) = targets.get(index) else {
                break;
            };
            let Some(stats) = crate::stats::analyse_cancellable(path, cancelled) else {
                break;
            };
            if tx.send((name.clone(), stats.total)).is_err() {
                break;
            }
        }
    });
}

fn collect_results(
    rx: &mpsc::Receiver<(String, FileSize)>,
    cancelled: &AtomicBool,
    cancel: &mut impl FnMut() -> bool,
    results: &mut Vec<(String, FileSize)>,
) {
    loop {
        if !cancelled.load(Ordering::Relaxed) && cancel() {
            cancelled.store(true, Ordering::Relaxed);
        }
        match rx.recv_timeout(CANCEL_POLL_INTERVAL) {
            Ok(item) => results.push(item),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}
