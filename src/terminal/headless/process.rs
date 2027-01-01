//! Purpose: Own a private pseudoterminal and reap its external child.

use super::{
    child::{Descendants, OwnedChild},
    master::Master,
    state::Generation,
    streams, ExternalOutcome, ExternalState, HeadlessHost,
};
use portable_pty::{native_pty_system, CommandBuilder};
use std::{
    io,
    process::Command,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub(super) fn run(
    host: &HeadlessHost,
    command: &Command,
    timeout: Option<Duration>,
    descendants: Descendants,
) -> io::Result<ExternalOutcome> {
    let (input, receiver) = mpsc::sync_channel(256);
    let generation = host.begin(input)?;
    let result = execute(host, generation, command, receiver, timeout, descendants);
    let state = match &result {
        Ok(outcome) => ExternalState::Exited { code: outcome.code },
        Err(error) if error.kind() == io::ErrorKind::Interrupted => ExternalState::Cancelled,
        Err(_) => ExternalState::Failed,
    };
    host.finish(generation, state);
    result
}

fn execute(
    host: &HeadlessHost,
    generation: Generation,
    command: &Command,
    input: mpsc::Receiver<Vec<u8>>,
    timeout: Option<Duration>,
    descendants: Descendants,
) -> io::Result<ExternalOutcome> {
    check_directory(command)?;
    let pair = native_pty_system()
        .openpty(host.pty_size())
        .map_err(pty_error)?;
    let reader = pair.master.try_clone_reader().map_err(pty_error)?;
    let writer = pair.master.take_writer().map_err(pty_error)?;
    let spawned = pair
        .slave
        .spawn_command(builder(command))
        .map_err(pty_error)?;
    let mut child = OwnedChild::new(spawned, pair.master, descendants)?;
    drop(pair.slave);
    let (replies, responses) = mpsc::sync_channel(8);
    let output = streams::read(reader, host.clone(), generation, replies, child.master())?;
    streams::write(writer, input, responses, host.clone(), generation)?;
    let status = wait(&mut child, host, timeout);
    if status.is_err() {
        child.stop()?;
    }
    drop(child);
    outcome(host, status, streams::collect(output))
}

fn outcome(
    host: &HeadlessHost,
    status: io::Result<portable_pty::ExitStatus>,
    bytes: io::Result<Vec<u8>>,
) -> io::Result<ExternalOutcome> {
    let bytes = bytes.inspect_err(|error| {
        crate::diagnostics::log_error(&format!("Cannot collect private terminal output: {error}"));
    });
    let status = status?;
    // Closing PTY input on cancellation can also let a child exit during poll.
    host.check_cancelled()?;
    Ok(ExternalOutcome {
        code: status.exit_code(),
        output: bytes?,
    })
}

fn check_directory(command: &Command) -> io::Result<()> {
    // portable-pty falls back to HOME when its requested cwd is not a directory.
    // A file operation must report that failure before a child can run elsewhere.
    if let Some(directory) = command.get_current_dir() {
        if !std::fs::metadata(directory)?.is_dir() {
            return Err(io::Error::from(io::ErrorKind::NotADirectory));
        }
    }
    Ok(())
}

fn builder(command: &Command) -> CommandBuilder {
    let mut builder = CommandBuilder::new(command.get_program());
    builder.args(command.get_args());
    if let Some(directory) = command.get_current_dir() {
        #[cfg(windows)]
        let directory = crate::windows::console_directory(directory);
        builder.cwd(directory);
    }
    for (name, value) in command.get_envs() {
        match value {
            Some(value) => builder.env(name, value),
            None => builder.env_remove(name),
        }
    }
    builder.env("TERM", "xterm-256color");
    builder
}

fn wait(
    child: &mut OwnedChild,
    host: &HeadlessHost,
    timeout: Option<Duration>,
) -> io::Result<portable_pty::ExitStatus> {
    let deadline = timeout.map(|limit| Instant::now() + limit);
    let mut size = child.master().size()?;
    loop {
        resize(child.master(), host, &mut size)?;
        host.check_cancelled()?;
        if let Some(status) = child.poll()? {
            return Ok(status);
        }
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            // A cancellation can arrive during an unsuccessful child poll.
            host.check_cancelled()?;
            return Err(io::Error::new(io::ErrorKind::TimedOut, "Command timed out"));
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn pty_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!("Cannot create private terminal: {error}"))
}

fn resize(
    master: &Master,
    host: &HeadlessHost,
    previous: &mut portable_pty::PtySize,
) -> io::Result<()> {
    let size = host.pty_size();
    if size != *previous {
        master.resize(size)?;
        *previous = size;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
