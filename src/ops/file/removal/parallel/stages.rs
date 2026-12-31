//! Purpose: The caller's side of a stage: stream progress, poll for cancel,
//! and hand back the first error the workers kept.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;
use std::time::Duration;

use super::Coordinator;

const POLL_SLICE: Duration = Duration::from_millis(15);

struct ProgressStep {
    discovered: u64,
    removed: u64,
    current: Option<PathBuf>,
    idle: bool,
    stopped: bool,
}

impl Coordinator {
    pub(super) fn drive_stage(
        &self,
        cancel: &mut dyn FnMut(bool) -> bool,
        painted: &mut bool,
    ) -> io::Result<()> {
        loop {
            let step = self.take_progress_or_wait();
            *painted = crate::progress::delete_progress(
                step.discovered,
                step.removed,
                step.current.as_deref(),
            );
            if step.stopped {
                return Err(self.take_error());
            }
            if cancel(*painted) {
                self.stop_workers();
                return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
            }
            if step.idle {
                return Ok(());
            }
        }
    }

    fn take_progress_or_wait(&self) -> ProgressStep {
        let mut queue = self.lock();
        if queue.discovered == 0
            && queue.removed == 0
            && !self.stop.load(Ordering::Acquire)
            && !(queue.active == 0 && queue.tasks.is_empty())
        {
            let (next, _) = self
                .main_cv
                .wait_timeout(queue, POLL_SLICE)
                .unwrap_or_else(PoisonError::into_inner);
            queue = next;
        }
        ProgressStep {
            discovered: std::mem::take(&mut queue.discovered),
            removed: std::mem::take(&mut queue.removed),
            current: queue.current.take(),
            idle: queue.active == 0 && queue.tasks.is_empty(),
            stopped: self.stop.load(Ordering::Acquire),
        }
    }

    pub(super) fn take_error(&self) -> io::Error {
        let fallback = io::Error::last_os_error;
        self.lock().error.take().unwrap_or_else(fallback)
    }
}
