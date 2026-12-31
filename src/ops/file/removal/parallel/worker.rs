//! Purpose: Worker-thread execution for parallel directory scanning, batched
//! file unlinking, and empty-directory removal.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{atomic::Ordering, PoisonError};

#[cfg(any(test, tarpaulin))]
use super::super::{test_support::Window, RemovalStep};
use super::{Coordinator, EntryItem, LinkKind, Listed, Task, BATCH_SIZE};
use crate::utils::FailedAt;

type DirItem = (usize, PathBuf);

fn inspect_entry(
    dir: &Path,
    entry: io::Result<Listed>,
    #[cfg(any(test, tarpaulin))] forced: Option<RemovalStep>,
) -> io::Result<(PathBuf, bool, LinkKind)> {
    #[cfg(any(test, tarpaulin))]
    super::super::forced_with(forced, RemovalStep::NextEntry).map_err(FailedAt::for_path(dir))?;
    let (path, kind) = entry.map_err(FailedAt::for_path(dir))?;
    #[cfg(any(test, tarpaulin))]
    super::super::forced_with(forced, RemovalStep::EntryKind).map_err(FailedAt::for_path(&path))?;
    let (is_dir, link) = kind.map_err(FailedAt::for_path(&path))?;
    Ok((path, is_dir, link))
}

impl Coordinator {
    pub(super) fn worker_loop(&self) {
        while let Some(task) = self.next_task() {
            if let Err(error) = self.run_task(task) {
                self.fail(error);
            }
            self.finish_task();
        }
    }

    pub(super) fn fail(&self, error: io::Error) {
        {
            let mut queue = self.lock();
            self.stop.store(true, Ordering::Release);
            if queue.error.is_none() {
                queue.error = Some(error);
            }
        }
        self.work_cv.notify_all();
        self.main_cv.notify_one();
    }

    fn next_task(&self) -> Option<Task> {
        let mut queue = self.lock();
        loop {
            if self.is_stopped() {
                return None;
            }
            if let Some(task) = queue.tasks.pop() {
                queue.active += 1;
                return Some(task);
            }
            queue = self
                .work_cv
                .wait(queue)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn finish_task(&self) {
        let wake_main = {
            let mut queue = self.lock();
            queue.active -= 1;
            self.is_stopped() || (queue.active == 0 && queue.tasks.is_empty())
        };
        if wake_main {
            self.main_cv.notify_one();
        }
    }

    fn run_task(&self, task: Task) -> io::Result<()> {
        match task {
            Task::ScanDir { path, depth } => self.scan_dir(&path, depth),
            Task::UnlinkFiles(files) => self.unlink_files(files),
            Task::RemoveDirs(dirs) => self.remove_dirs(dirs),
        }
    }

    pub(super) fn scan_dir(&self, dir: &Path, depth: usize) -> io::Result<()> {
        #[cfg(any(test, tarpaulin))]
        super::super::forced_with(self.forced, RemovalStep::ListFolder)
            .map_err(FailedAt::for_path(dir))?;
        #[cfg(any(test, tarpaulin))]
        super::super::test_support::before(self.hook.as_ref(), Window::List, Some(dir));
        let entries = self.tree.list(dir).map_err(FailedAt::for_path(dir))?;
        let mut subdirs = Vec::new();
        let mut batch = Vec::with_capacity(BATCH_SIZE);
        for entry in entries.take_while(|_| !self.is_stopped()) {
            let (path, is_dir, link) = inspect_entry(
                dir,
                entry,
                #[cfg(any(test, tarpaulin))]
                self.forced,
            )?;
            self.collect_entry(depth, (path, link), is_dir, &mut subdirs, &mut batch);
        }
        self.flush_scan(subdirs, batch);
        Ok(())
    }

    pub(super) fn collect_entry(
        &self,
        depth: usize,
        item: EntryItem,
        is_dir: bool,
        subdirs: &mut Vec<DirItem>,
        batch: &mut Vec<EntryItem>,
    ) {
        if is_dir {
            subdirs.push((depth + 1, item.0));
            if subdirs.len() >= BATCH_SIZE {
                self.push_subdirs(std::mem::take(subdirs));
            }
            return;
        }
        batch.push(item);
        if batch.len() >= BATCH_SIZE {
            self.push_unlink_batch(std::mem::take(batch));
        }
    }

    pub(super) fn flush_scan(&self, subdirs: Vec<DirItem>, batch: Vec<EntryItem>) {
        if !subdirs.is_empty() {
            self.push_subdirs(subdirs);
        }
        if !batch.is_empty() {
            self.push_unlink_batch(batch);
        }
    }

    fn push_subdirs(&self, subdirs: Vec<DirItem>) {
        let mut queue = self.lock();
        for (depth, path) in subdirs {
            queue.dirs.push((depth, path.clone()));
            queue.tasks.push(Task::ScanDir { path, depth });
        }
        drop(queue);
        self.work_cv.notify_all();
    }

    fn push_unlink_batch(&self, batch: Vec<EntryItem>) {
        let count = u64::try_from(batch.len()).unwrap_or(u64::MAX);
        let sample = batch.first().map(|(path, _)| path.clone());
        let mut queue = self.lock();
        queue.discovered = queue.discovered.saturating_add(count);
        if queue.current.is_none() {
            queue.current = sample;
        }
        queue.tasks.push(Task::UnlinkFiles(batch));
        drop(queue);
        self.work_cv.notify_one();
        self.main_cv.notify_one();
    }
}
