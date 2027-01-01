//! Bounded, payload-free incident history for the current process.
use super::{millis, Duration, Performance};
use std::collections::VecDeque;

fn remember<T>(events: &mut VecDeque<T>, event: T) {
    if events.len() >= 40 {
        events.pop_front();
    }
    events.push_back(event);
}

fn stamp() -> String {
    jiff::Timestamp::now().strftime("%H:%M:%S UTC").to_string()
}

impl Performance {
    pub(super) fn slow(&mut self, action: &str, work: Duration, render: Duration) {
        let cause = if render > work {
            "frame rendering"
        } else {
            "action processing"
        };
        let line = format!(
            "{}  {action} | work {:.1} ms | draw {:.1} ms | dominated by {cause}",
            stamp(),
            millis(work),
            millis(render)
        );
        remember(&mut self.recent, line);
    }

    pub(crate) fn observe(&mut self, kind: &'static str) {
        remember(&mut self.errors, kind);
        remember(&mut self.recent, format!("{}  {kind}", stamp()));
    }

    pub(crate) fn diagnostics(&self) -> Vec<String> {
        let mut lines = vec![
            format!(
                "Recent events | {} errors retained | newest first",
                self.errors.len()
            ),
            "Slow actions >= 100 ms. Idle input and external program waits excluded.".to_owned(),
            "Work includes I/O and processing. Draw measures terminal frame rendering.".to_owned(),
        ];
        lines.extend(self.recent.iter().rev().cloned());
        if self.recent.is_empty() {
            lines.push("No slow actions or reported errors yet.".to_owned());
        }
        lines.push(String::new());
        lines.extend(self.report());
        lines
    }
}
#[cfg(test)]
mod tests;
