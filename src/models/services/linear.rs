//! Linear session and the data exchanged with the API worker.
mod actions;
#[cfg(test)]
mod tests;

use crate::lineedit::LineEditor;
use std::sync::Arc;
use zeroize::Zeroizing;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Access {
    #[default]
    Offline,
    BrowserOnly,
    Network,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub(crate) id: String,
    pub(crate) identifier: String,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) state: String,
    pub(crate) assignee: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    List(Option<String>),
    Update {
        id: String,
        title: Option<String>,
        description: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    List {
        issues: Vec<Issue>,
        next: Option<String>,
    },
    Updated(Issue),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Title,
    Description,
}

#[derive(Clone, Default)]
pub enum Mode {
    #[default]
    Connect,
    List,
    Detail {
        scroll: usize,
    },
    Edit {
        title: LineEditor,
        description: LineEditor,
        field: Field,
    },
}

#[derive(Clone, Default)]
enum Work {
    #[default]
    Idle,
    Queued(Request, usize),
    Running(usize),
}

pub type Key = Arc<Zeroizing<String>>;

/// One modal session. Closing the overlay drops its credential.
#[derive(Clone, Default)]
pub struct Dialog {
    pub(crate) issues: Vec<Issue>,
    pub(crate) selected: usize,
    pub(crate) page: usize,
    pub(crate) next: Option<String>,
    pub(crate) mode: Mode,
    pub(crate) error: Option<String>,
    pub(crate) generation: Arc<()>,
    cursors: Vec<String>,
    key: Option<Key>,
    work: Work,
}

impl Dialog {
    pub(crate) const fn is_busy(&self) -> bool {
        !matches!(self.work, Work::Idle)
    }

    pub(crate) fn connect(&mut self, key: String) {
        let key = Zeroizing::new(key);
        if key
            .trim()
            .strip_prefix("lin_api_")
            .is_none_or(str::is_empty)
            || key.len() > 1024
            || !key.trim().bytes().all(|b| b.is_ascii_graphic())
        {
            self.error = Some("Copy a Linear personal API key and try again".into());
            return;
        }
        *self = Self {
            key: Some(Arc::new(key)),
            ..Self::default()
        };
        self.list(0);
    }

    pub(crate) fn list(&mut self, page: usize) {
        if page >= 100 || (page > self.page && self.next.is_none()) {
            self.error = Some("No more pages".into());
            return;
        }
        let after = page
            .checked_sub(1)
            .and_then(|i| self.cursors.get(i))
            .cloned();
        self.queue(Request::List(after), page);
    }

    fn queue(&mut self, request: Request, page: usize) {
        self.error = None;
        self.work = Work::Queued(request, page);
    }

    pub(crate) fn take(&mut self) -> Option<(Key, Request)> {
        let key = Arc::clone(self.key.as_ref()?);
        match std::mem::take(&mut self.work) {
            Work::Queued(request, page) => {
                self.work = Work::Running(page);
                Some((key, request))
            }
            other => {
                self.work = other;
                None
            }
        }
    }

    pub(crate) fn finish(&mut self, result: Result<Reply, String>) {
        let Work::Running(page) = self.work else {
            return;
        };
        self.work = Work::Idle;
        match result {
            Err(error) => {
                self.error = Some(error);
                return;
            }
            Ok(Reply::List { issues, next }) => {
                self.issues = issues;
                self.page = page;
                self.selected = 0;
                self.cursors.truncate(page);
                self.cursors.extend(next.iter().cloned());
                self.next = next;
            }
            Ok(Reply::Updated(issue)) => {
                if let Some(row) = self.issues.get_mut(self.selected) {
                    *row = issue;
                }
            }
        }
        self.mode = Mode::List;
    }
}
