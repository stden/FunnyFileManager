//! Purpose: Parallel directory tree removal: concurrent folder discovery and
//! batched file unlinking in Stage 1, followed by deepest-first directory
//! removal in Stage 2, with streaming progress and cancellation on the caller.

use std::cmp::Reverse;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

#[cfg(any(test, tarpaulin))]
use super::RemovalStep;

#[cfg(unix)]
mod anchored;
#[cfg(not(unix))]
mod by_path;
mod removing;
mod stages;
mod worker;

#[cfg(unix)]
use anchored::{LinkKind, Listed, Tree};
#[cfg(not(unix))]
use by_path::{LinkKind, Listed, Tree};

pub(super) const BATCH_SIZE: usize = 16;

type EntryItem = (PathBuf, LinkKind);

pub(super) enum Task {
    ScanDir { path: PathBuf, depth: usize },
    UnlinkFiles(Vec<EntryItem>),
    RemoveDirs(Vec<PathBuf>),
}

#[derive(Default)]
pub(super) struct Queue {
    pub(super) tasks: Vec<Task>,
    pub(super) active: usize,
    pub(super) dirs: Vec<(usize, PathBuf)>,
    pub(super) discovered: u64,
    pub(super) removed: u64,
    pub(super) current: Option<PathBuf>,
    pub(super) error: Option<io::Error>,
}

pub(super) struct Coordinator {
    tree: Tree,
    mutex: Mutex<Queue>,
    pub(super) work_cv: Condvar,
    pub(super) main_cv: Condvar,
    pub(super) stop: AtomicBool,
    #[cfg(any(test, tarpaulin))]
    pub(super) forced: Option<RemovalStep>,
    #[cfg(any(test, tarpaulin))]
    pub(super) hook: Option<super::test_support::Hook>,
}

pub(super) fn clamp_workers(available: Option<std::num::NonZeroUsize>) -> usize {
    available.map_or(4, |count| count.get().clamp(2, 12))
}

fn worker_count() -> usize {
    clamp_workers(std::thread::available_parallelism().ok())
}

pub(super) fn remove_tree(root: &Path, cancel: &mut dyn FnMut(bool) -> bool) -> io::Result<()> {
    crate::progress::entering(root);
    let coordinator = Coordinator::new(
        root,
        #[cfg(any(test, tarpaulin))]
        super::FORCE_REMOVAL_FAILURE.get(),
    );
    let mut painted = false;
    std::thread::scope(|scope| {
        for _ in 0..worker_count() {
            scope.spawn(|| coordinator.worker_loop());
        }
        let result = coordinator.run_stages(cancel, &mut painted);
        coordinator.stop_workers();
        result
    })
}

impl Coordinator {
    fn new(root: &Path, #[cfg(any(test, tarpaulin))] forced: Option<RemovalStep>) -> Self {
        let initial = root.to_path_buf();
        Self {
            tree: Tree::new(root),
            mutex: Mutex::new(Queue {
                tasks: vec![Task::ScanDir {
                    path: initial.clone(),
                    depth: 0,
                }],
                dirs: vec![(0, initial)],
                ..Queue::default()
            }),
            work_cv: Condvar::new(),
            main_cv: Condvar::new(),
            stop: AtomicBool::new(false),
            #[cfg(any(test, tarpaulin))]
            forced,
            #[cfg(any(test, tarpaulin))]
            hook: super::test_support::BEFORE_FOLDER.with_borrow(Clone::clone),
        }
    }

    pub(super) fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, Queue> {
        self.mutex.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn stop_workers(&self) {
        {
            let _guard = self.lock();
            self.stop.store(true, Ordering::Release);
        }
        self.work_cv.notify_all();
    }

    fn run_stages(
        &self,
        cancel: &mut dyn FnMut(bool) -> bool,
        painted: &mut bool,
    ) -> io::Result<()> {
        self.drive_stage(cancel, painted)?;
        let mut dirs = std::mem::take(&mut self.lock().dirs);
        dirs.sort_unstable_by_key(|(depth, _)| Reverse(*depth));
        for level in dirs.chunk_by(|left, right| left.0 == right.0) {
            self.enqueue_dir_level(level);
            self.drive_stage(cancel, painted)?;
        }
        Ok(())
    }

    fn enqueue_dir_level(&self, level: &[(usize, PathBuf)]) {
        {
            let mut queue = self.lock();
            for chunk in level.chunks(BATCH_SIZE) {
                let paths = chunk.iter().map(|(_, path)| path.clone()).collect();
                queue.tasks.push(Task::RemoveDirs(paths));
            }
        }
        self.work_cv.notify_all();
    }
}

#[cfg(test)]
mod tests;
