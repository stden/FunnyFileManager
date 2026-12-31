//! Purpose: End the threads reading a server's pipes once the server is gone.
//!
//! Killing the server's group closes the pipes only when nobody else holds
//! them. A helper the server started in a session of its own survives the kill
//! and may have inherited stdout and stderr, so a reader waiting for the end
//! of the pipe would wait for that helper's whole life — and closing the
//! server joins its readers.

use std::io::{self, Read};

/// What a stopped reader still takes: everything the dead server left in the
/// pipe fits, while a helper that keeps printing cannot hold the reader.
#[cfg(unix)]
const LEFTOVER_LIMIT: usize = 1024 * 1024;

/// The writing end of the stop pipe, and the end every reader watches.
#[cfg(unix)]
pub(super) struct Stop {
    signal: io::PipeWriter,
    watched: io::PipeReader,
}

#[cfg(unix)]
impl Stop {
    pub fn new() -> io::Result<Self> {
        let (watched, signal) = io::pipe()?;
        Ok(Self { signal, watched })
    }

    pub fn guard<R>(&self, source: R) -> io::Result<Stoppable<R>> {
        Ok(Stoppable {
            source,
            stopped: self.watched.try_clone()?,
            leftover: LEFTOVER_LIMIT,
        })
    }

    /// Tell every reader to finish what is already in its pipe and end.
    pub fn signal(&mut self) {
        // The byte is never read, so it stays visible to every reader. Closing
        // the pipe would not do: a child forked meanwhile may hold a copy.
        drop(io::Write::write_all(&mut self.signal, &[0]));
    }
}

/// `source`, reading as ended once [`Stop::signal`] was called and nothing is
/// left in the pipe.
#[cfg(unix)]
pub(super) struct Stoppable<R> {
    source: R,
    stopped: io::PipeReader,
    leftover: usize,
}

#[cfg(unix)]
impl<R: Read + std::os::fd::AsFd> Read for Stoppable<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        use rustix::event::{poll, PollFd, PollFlags};

        let (readable, stopped) = {
            let mut watched = [
                PollFd::new(&self.source, PollFlags::IN),
                PollFd::new(&self.stopped, PollFlags::IN),
            ];
            poll(&mut watched, None)?;
            let [source, stopped] = &watched;
            (!source.revents().is_empty(), !stopped.revents().is_empty())
        };
        if !stopped {
            return self.source.read(buffer);
        }
        if !readable || self.leftover == 0 {
            return Ok(0);
        }
        let read = self.source.read(buffer)?;
        self.leftover = self.leftover.saturating_sub(read);
        Ok(read)
    }
}

/// On Windows closing the job kills every descendant, so the pipes always end.
#[cfg(not(unix))]
pub(super) struct Stop;

#[cfg(not(unix))]
#[allow(
    clippy::unnecessary_wraps,
    clippy::unused_self,
    reason = "shares the Unix signatures, where the operations can fail"
)]
impl Stop {
    pub const fn new() -> io::Result<Self> {
        Ok(Self)
    }

    pub fn guard<R: Read>(&self, source: R) -> io::Result<R> {
        Ok(source)
    }

    pub const fn signal(&self) {}
}

#[cfg(all(test, unix))]
mod tests;
