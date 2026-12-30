//! Purpose: Run one copy or move batch off the terminal thread while it shows progress and polls cancellation.

use std::{
    io,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

use crate::copy::Purpose;
use crate::progress::{self, Operation, Painter, Phase, Snapshot, Tally};

#[cfg(test)]
thread_local! {
    static REFUSE_WORKER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn run<T: Send>(
    purpose: Purpose,
    sources: &[PathBuf],
    transfer: impl FnOnce() -> T + Send,
) -> io::Result<T> {
    if !progress::background_transfers() {
        return Ok(transfer());
    }
    #[cfg(test)]
    if REFUSE_WORKER.replace(false) {
        return Err(io::Error::other("injected worker startup error"));
    }
    run_worker(
        initial_snapshot(purpose, sources),
        transfer,
        super::super::live_cancel(),
    )
}

fn initial_snapshot(purpose: Purpose, sources: &[PathBuf]) -> Snapshot {
    let (phase, files) = match purpose {
        Purpose::Copy => (Phase::Scanning, 0),
        Purpose::Move => (
            Phase::Working,
            u64::try_from(sources.len()).unwrap_or(u64::MAX),
        ),
    };
    Snapshot {
        operation: Operation::of(purpose),
        phase,
        current: sources.first().cloned().unwrap_or_default(),
        transfer: None,
        done: Tally::default(),
        total: Tally { files, bytes: 0 },
        elapsed: Duration::ZERO,
    }
}

struct Relay(SyncSender<Snapshot>);

impl Painter for Relay {
    fn paint(&mut self, snapshot: &Snapshot) {
        // A slow terminal must not hold up the file worker.
        drop(self.0.try_send(snapshot.clone()));
    }
}

fn run_worker<T: Send>(
    initial: Snapshot,
    transfer: impl FnOnce() -> T + Send,
    cancel: impl FnMut(bool) -> bool,
) -> io::Result<T> {
    let (frames, updates) = mpsc::sync_channel(1);
    let (finished, completion) = mpsc::channel::<()>();
    let cancelled = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&cancelled);
    thread::scope(|scope| {
        let worker = thread::Builder::new()
            .name("ffm-transfer".to_owned())
            .spawn_scoped(scope, move || {
                let _progress = progress::install(Box::new(Relay(frames)));
                let _scope = progress::transfer_scope(Some(worker_cancel));
                let result = transfer();
                // Closing the channel wakes the terminal as soon as the worker finishes.
                drop(finished);
                result
            })?;
        supervise(&completion, &updates, initial, &cancelled, cancel);
        worker.join().map_err(|_panic_reported_by_hook| {
            io::Error::other("file transfer worker stopped unexpectedly")
        })
    })
}

fn supervise(
    completion: &Receiver<()>,
    updates: &Receiver<Snapshot>,
    mut initial: Snapshot,
    cancelled: &AtomicBool,
    mut cancel: impl FnMut(bool) -> bool,
) {
    let started = Instant::now();
    let mut shown = false;
    while completion.recv_timeout(super::super::CANCEL_POLL_INTERVAL)
        == Err(RecvTimeoutError::Timeout)
    {
        if let Ok(snapshot) = updates.try_recv() {
            progress::relay(&snapshot);
            shown = true;
        } else if !shown && started.elapsed() >= progress::SHOWN_EVERY {
            // A slow filesystem may not have returned from the first request yet.
            initial.elapsed = started.elapsed();
            progress::relay(&initial);
            shown = true;
        }
        if cancel(shown) {
            cancelled.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests;
