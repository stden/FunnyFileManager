//! Purpose: Run the unbounded disk usage scan off the UI thread, only while its dialog lives.

use super::Redraw;
use crate::models::space_analysis::{Scan, SpaceAnalysisDialog};
use crate::models::{App, Overlay};
use crate::status::Status;
use std::io;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, TryRecvError},
    Arc,
};

struct Pending {
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<io::Result<SpaceAnalysisDialog>>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

fn start(folder: PathBuf) -> io::Result<Pending> {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = Arc::clone(&cancel);
    std::thread::Builder::new()
        .name("ffm-disk-usage".to_owned())
        .spawn(move || {
            let result = crate::ops::space_analysis::full_scan(&folder, &stop);
            drop(sender.send(result)); // The dialog can be closed at any time.
        })?;
    Ok(Pending { cancel, receiver })
}

#[derive(Default)]
pub(super) struct SpaceJobs {
    pending: Option<Pending>,
}

impl SpaceJobs {
    fn launch(
        &mut self,
        dialog: &mut SpaceAnalysisDialog,
        spawn: impl FnOnce(PathBuf) -> io::Result<Pending>,
    ) -> Redraw {
        self.pending = None;
        match spawn(dialog.folder.clone()) {
            Ok(pending) => {
                self.pending = Some(pending);
                dialog.scan = Scan::Running;
            }
            Err(error) => dialog.scan = Scan::Failed(error.to_string()),
        }
        Redraw::Needed
    }

    pub(super) fn pump(&mut self, app: &mut App) -> Redraw {
        let Overlay::SpaceAnalysis(dialog) = &mut app.overlay else {
            self.pending = None;
            return Redraw::Unchanged;
        };
        match dialog.scan {
            Scan::Queued => self.launch(dialog, start),
            Scan::Running => {
                let response = self.pending.as_ref().map(|job| job.receiver.try_recv());
                match response {
                    Some(Err(TryRecvError::Empty)) => return Redraw::Unchanged,
                    Some(Ok(Ok(result))) => {
                        **dialog = result;
                        app.set_status(Status::Cleared);
                    }
                    Some(Ok(Err(error))) => dialog.scan = Scan::Failed(error.to_string()),
                    _ => dialog.scan = Scan::Failed("Scan worker stopped".to_owned()),
                }
                self.pending = None;
                Redraw::Needed
            }
            _ => {
                self.pending = None;
                Redraw::Unchanged
            }
        }
    }
}

#[cfg(test)]
mod tests;
