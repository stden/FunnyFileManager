//! Purpose: Unit tests for `collect_until` budget expiry and `drain` stream edge cases.

use std::io::{self, Read};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Barrier};
use std::time::{Duration, Instant};

use super::{collect_until, drain, CHUNK_SIZE};

struct OverRead;

impl Read for OverRead {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Ok(CHUNK_SIZE + 1)
    }
}

struct TwoChunks {
    step: usize,
    dropped: Arc<Barrier>,
}

impl Read for TwoChunks {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.step += 1;
        match self.step {
            1 => {
                buf[0] = b'a';
                Ok(1)
            }
            2 => {
                self.dropped.wait();
                buf[0] = b'b';
                Ok(1)
            }
            _ => Ok(0),
        }
    }
}

#[test]
fn collect_until_returns_immediately_when_deadline_already_passed() {
    let (_tx, rx) = mpsc::channel();
    let expired = Instant::now().checked_sub(Duration::from_secs(1)).unwrap();
    let out = collect_until(&rx, expired);
    assert_eq!(out, b"");
}

#[test]
fn drain_stops_cleanly_when_reader_exceeds_buffer_contract() {
    let rx = drain(Some(OverRead));
    assert!(rx.recv_timeout(Duration::from_secs(2)).is_err());
}

#[test]
fn drain_stops_when_receiver_is_dropped_mid_stream() {
    let dropped = Arc::new(Barrier::new(2));
    let rx = drain(Some(TwoChunks {
        step: 0,
        dropped: Arc::clone(&dropped),
    }));
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(2)).expect("first"),
        b"a"
    );
    drop(rx);
    dropped.wait();
}

/// The most output one pipe may keep in memory, with room for the notice.
const KEPT_AT_MOST: usize = 16 * 1024 * 1024 + 1024;

/// Prints `left` bytes and counts those that were read.
struct Printer {
    left: usize,
    read: Arc<AtomicUsize>,
}

impl Read for Printer {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let count = buf.len().min(self.left);
        buf[..count].fill(b'y');
        self.left -= count;
        self.read.fetch_add(count, Ordering::SeqCst);
        Ok(count)
    }
}

#[test]
fn output_past_the_limit_is_read_to_the_end_but_not_kept_in_memory() {
    let printed = 3 * KEPT_AT_MOST;
    let read = Arc::new(AtomicUsize::new(0));
    let rx = drain(Some(Printer {
        left: printed,
        read: Arc::clone(&read),
    }));

    // The iterator ends when the reader thread has seen the end of the pipe.
    let kept: usize = rx.iter().map(|chunk| chunk.len()).sum();

    assert!(
        kept <= KEPT_AT_MOST,
        "{kept} of {printed} bytes kept, at most {KEPT_AT_MOST} expected"
    );
    assert_eq!(read.load(Ordering::SeqCst), printed);
}

/// A program that prints forever; dropping `_ended` tells the test that the
/// reader thread let go of the pipe.
struct Endless {
    _ended: mpsc::Sender<()>,
}

impl Read for Endless {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        buf.fill(b'y');
        Ok(buf.len())
    }
}

#[test]
fn reader_past_the_limit_still_stops_once_nobody_listens() {
    let (ended, reader_ended) = mpsc::channel();
    let rx = drain(Some(Endless { _ended: ended }));
    let mut seen = 0;
    while seen < KEPT_AT_MOST - 1024 {
        seen += rx.recv().expect("endless output").len();
    }
    drop(rx);

    // The bound only turns a regression into a failure; the event is the drop.
    assert_eq!(
        reader_ended.recv_timeout(Duration::from_secs(30)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
}

#[test]
fn draining_absent_pipe_closes_immediately() {
    let rx = drain::<Endless>(None);
    assert!(rx.recv().is_err());
}
