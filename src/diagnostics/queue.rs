//! Bounded background log delivery; the input thread never waits on the sink.

use std::{
    io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc, OnceLock,
    },
    thread,
    time::SystemTime,
};

mod file_sink;

const CAPACITY: usize = 1_024;
static LOGGER: OnceLock<Option<LogQueue>> = OnceLock::new();

use file_sink::FileSink;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Destination {
    Action,
    Error,
}

#[derive(Debug)]
struct Record {
    destination: Destination,
    line: String,
    captured: SystemTime,
}

impl Record {
    fn new(destination: Destination, line: &str) -> Self {
        Self {
            destination,
            line: line.to_owned(),
            captured: SystemTime::now(),
        }
    }
}

#[derive(Debug)]
enum Message {
    Record(Record),
    Flush(mpsc::Sender<()>),
    Compact(mpsc::Sender<io::Result<u64>>),
}

trait LogSink {
    fn write(&mut self, record: Record);
    fn flush(&mut self);

    /// Close any open log and trim it. The default keeps a test sink unchanged.
    fn compact(&mut self) -> io::Result<u64> {
        Ok(0)
    }
}

impl<F: FnMut(Record)> LogSink for F {
    fn write(&mut self, record: Record) {
        self(record);
    }

    fn flush(&mut self) {}
}

struct LogQueue {
    sender: SyncSender<Message>,
    dropped: Arc<AtomicU64>,
    directory: PathBuf,
}

impl LogQueue {
    fn start(directory: &Path) -> io::Result<Self> {
        let mut queue = Self::with_sink(FileSink::new(directory))?;
        queue.directory = directory.to_path_buf();
        Ok(queue)
    }

    fn with_sink(sink: impl LogSink + Send + 'static) -> io::Result<Self> {
        let (sender, receiver) = mpsc::sync_channel(CAPACITY);
        let dropped = Arc::new(AtomicU64::new(0));
        let losses = Arc::clone(&dropped);
        let worker = thread::Builder::new()
            .name("ffm-diagnostics".into())
            .spawn(move || write_messages(&receiver, &losses, sink))?;
        // One process-lifetime writer; flush waits for its accepted records at exit.
        drop(worker);
        Ok(Self {
            sender,
            dropped,
            directory: PathBuf::new(),
        })
    }

    fn compact(&self) -> io::Result<u64> {
        let (done, received) = mpsc::channel();
        if self.sender.send(Message::Compact(done)).is_err() {
            return Err(io::Error::other("Diagnostic log writer has stopped"));
        }
        received
            .recv()
            .unwrap_or_else(|_| Err(io::Error::other("Diagnostic log writer has stopped")))
    }

    fn record(&self, destination: Destination, line: &str) {
        let record = Record::new(destination, line);
        if self.sender.try_send(Message::Record(record)).is_err() {
            // Logging is best effort: slow or failed storage must never block input.
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn flush(&self) {
        let (done, received) = mpsc::channel();
        if self.sender.send(Message::Flush(done)).is_ok() {
            // A failed writer cannot change the application's exit result.
            received.recv().unwrap_or(());
        }
    }
}

fn write_messages(receiver: &Receiver<Message>, dropped: &AtomicU64, mut sink: impl LogSink) {
    while let Ok(first) = receiver.recv() {
        let mut current = Some(first);
        while let Some(message) = current {
            handle_message(message, dropped, &mut sink);
            current = receiver.try_recv().ok();
        }
        sink.flush();
    }
}

fn handle_message(message: Message, dropped: &AtomicU64, sink: &mut impl LogSink) {
    match message {
        Message::Record(record) => sink.write(record),
        Message::Compact(done) => {
            // The caller may have stopped waiting; logging remains best effort.
            done.send(sink.compact()).unwrap_or(());
        }
        Message::Flush(done) => {
            let omitted = dropped.swap(0, Ordering::Relaxed);
            if omitted > 0 {
                sink.write(Record::new(
                    Destination::Error,
                    &format!("ERROR: Diagnostic queue saturated; {omitted} records omitted"),
                ));
            }
            sink.flush();
            // The caller may have stopped waiting; logging remains best effort.
            done.send(()).unwrap_or(());
        }
    }
}

fn record_in(logger: Option<&LogQueue>, destination: Destination, line: &str) {
    if let Some(logger) = logger {
        logger.record(destination, line);
    }
}

pub(super) fn submit(directory: &Path, destination: Destination, line: &str) {
    // If the worker cannot start, skip diagnostics rather than doing I/O on input.
    record_in(
        LOGGER
            .get_or_init(|| LogQueue::start(directory).ok())
            .as_ref(),
        destination,
        line,
    );
}

pub(super) fn flush() {
    if let Some(Some(logger)) = LOGGER.get() {
        logger.flush();
    }
}

/// Trim the logs when this process's writer owns `directory`. `None` leaves
/// the caller to trim files the writer does not have open.
pub(super) fn compact_owned(directory: &Path) -> Option<io::Result<u64>> {
    let logger = LOGGER.get().and_then(Option::as_ref)?;
    (logger.directory == directory).then(|| logger.compact())
}

#[cfg(test)]
mod tests;
