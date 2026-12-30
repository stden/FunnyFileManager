//! Purpose: the read-write loop of a file copy where the kernel does not copy.

use std::io::{self, Read, Write};

use super::PROGRESS_CHUNK;

const MIN_COPY_BUFFER_BYTES: usize = 8 * 1024;
pub(super) const MAX_COPY_BUFFER_BYTES: usize = 1024 * 1024;

/// Copy `input` into `output` through one buffer of 8 KiB–1 MiB (by
/// `size_hint`), reporting every [`PROGRESS_CHUNK`] and the remainder.
///
/// Not `io::copy`: behind a `Take` that caps a progress chunk it loses the
/// `BufReader` specialisation and moves 8 KiB per system call.
pub(super) fn copy(
    size_hint: u64,
    mut input: impl Read,
    output: &mut impl Write,
    mut report: impl FnMut(u64),
) -> io::Result<()> {
    let capacity = usize::try_from(size_hint)
        .unwrap_or(MAX_COPY_BUFFER_BYTES)
        .clamp(MIN_COPY_BUFFER_BYTES, MAX_COPY_BUFFER_BYTES);
    let mut buffer = vec![0_u8; capacity];
    let mut unreported = 0_u64;
    loop {
        let filled = fill(&mut input, &mut buffer)?;
        output.write_all(buffer.get(..filled).unwrap_or_default())?;
        unreported = unreported.saturating_add(u64::try_from(filled).unwrap_or(u64::MAX));
        let done = filled < buffer.len();
        if unreported >= PROGRESS_CHUNK || (done && unreported > 0) {
            report(unreported);
            unreported = 0;
        }
        if done {
            return Ok(());
        }
    }
}

/// Read until `buffer` is full or the input ends.
fn fill(input: &mut impl Read, buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while let Some(rest) = buffer.get_mut(filled..).filter(|rest| !rest.is_empty()) {
        match input.read(rest) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

#[cfg(test)]
mod tests;
