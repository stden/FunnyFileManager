//! Purpose: The log files the diagnostics writer appends to, and trimming them
//! after those handles are closed.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::super::{logs, open_log_file, write_log_line};
use super::{Destination, LogSink, Record};
use logs::{ACTION_LOG, ERROR_LOG};

pub(super) struct FileSink {
    directory: PathBuf,
    actions: Option<io::BufWriter<std::fs::File>>,
    errors: Option<io::BufWriter<std::fs::File>>,
}

impl FileSink {
    pub(super) fn new(directory: &Path) -> Self {
        Self {
            directory: directory.to_path_buf(),
            actions: None,
            errors: None,
        }
    }
}

impl LogSink for FileSink {
    fn write(&mut self, record: Record) {
        let name = match record.destination {
            Destination::Action => ACTION_LOG,
            Destination::Error => ERROR_LOG,
        };
        let path = self.directory.join(name);
        let slot = match record.destination {
            Destination::Action => &mut self.actions,
            Destination::Error => &mut self.errors,
        };
        if slot.is_none() {
            *slot = open_log_file(&path).map(io::BufWriter::new);
        }
        if let Some(writer) = slot.as_mut() {
            write_log_line(writer, &record.line, record.captured);
        }
    }

    fn flush(&mut self) {
        if let Some(writer) = self.actions.as_mut() {
            drop(writer.flush());
        }
        if let Some(writer) = self.errors.as_mut() {
            drop(writer.flush());
        }
    }

    fn compact(&mut self) -> io::Result<u64> {
        self.flush();
        self.actions = None;
        self.errors = None;
        logs::shrink_directory(&self.directory)
    }
}
