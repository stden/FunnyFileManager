//! One Windows diagnostic worker per event loop. Closing a scan discards its result.

use super::{apply, backend, dialog_mut, BottleneckFinding, BottleneckMode, Work};
use crate::models::win_bottlenecks::BottleneckId;
use crate::models::{App, WinBottlenecksDialog};
use crate::status::Status;
use std::thread;

type Report = (Vec<BottleneckFinding>, Option<String>);

#[derive(Default)]
pub struct Jobs {
    pending: Option<thread::JoinHandle<Report>>,
}

pub(super) fn queue(app: &mut App, work: Work) {
    if let Some(dialog) = dialog_mut(app) {
        dialog.mode = BottleneckMode::Queued(work);
        app.set_status(Status::CommandOutput(work.label().to_owned()));
    }
}

impl Jobs {
    pub(crate) fn pump(&mut self, app: &mut App) -> bool {
        let Some(dialog) = dialog_mut(app) else {
            return self.collect(app);
        };
        let elevation = dialog.elevation;
        self.pump_with(app, move |work, selected| {
            let message = if work == Work::Apply {
                let temp = std::env::temp_dir();
                let fix = |id| backend::fix_one(id, &temp, &backend::run_system);
                Some(apply::fix_selected(&selected, elevation, fix))
            } else {
                None
            };
            (backend::probe_all(&backend::run_system), message)
        })
    }

    fn pump_with(
        &mut self,
        app: &mut App,
        run: impl FnOnce(Work, Vec<BottleneckId>) -> Report + Send + 'static,
    ) -> bool {
        let worker = thread::Builder::new().name("windows-diagnostics".into());
        self.pump_with_builder(app, worker, run)
    }

    fn pump_with_builder(
        &mut self,
        app: &mut App,
        worker: thread::Builder,
        run: impl FnOnce(Work, Vec<BottleneckId>) -> Report + Send + 'static,
    ) -> bool {
        let changed = self.collect(app);
        let Some(dialog) = dialog_mut(app) else {
            return changed;
        };
        let BottleneckMode::Queued(work) = dialog.mode else {
            return changed;
        };
        if self.pending.is_some() {
            return changed;
        }
        let selected = if work == Work::Apply {
            dialog.checked_ids()
        } else {
            Vec::new()
        };
        match worker.spawn(move || run(work, selected)) {
            Ok(handle) => {
                self.pending = Some(handle);
                dialog.mode = BottleneckMode::Running(work);
            }
            Err(error) => failed(app, format!("Cannot start Windows diagnostics: {error}")),
        }
        true
    }

    fn collect(&mut self, app: &mut App) -> bool {
        let Some(handle) = self.pending.take_if(|job| job.is_finished()) else {
            return false;
        };
        let report = handle.join();
        let Some(dialog) = dialog_mut(app) else {
            return false;
        };
        // A reopened dialog is still Queued and must get its own fresh sample.
        let BottleneckMode::Running(work) = dialog.mode else {
            return false;
        };
        let Ok((findings, message)) = report else {
            failed(app, "Windows diagnostics worker stopped".to_owned());
            return true;
        };
        if work == Work::Scan {
            *dialog = WinBottlenecksDialog::from_findings(findings, dialog.elevation);
        } else {
            dialog.set_findings(findings);
            dialog.mode = BottleneckMode::List;
        }
        let status = message.unwrap_or_else(|| dialog.summary.clone());
        app.set_status(Status::CommandOutput(status));
        true
    }
}

fn failed(app: &mut App, message: String) {
    if let Some(dialog) = dialog_mut(app) {
        dialog.mode = BottleneckMode::List;
        dialog.summary.clone_from(&message);
    }
    app.set_status(Status::Error(message));
}

#[cfg(test)]
mod tests;
