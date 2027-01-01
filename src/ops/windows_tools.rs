//! Purpose: Shared Windows system-tool execution and GUID parsing.

use std::{io, process::Output};

pub(super) fn ensure_success(
    program: &str,
    args: &[&str],
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    let output = run(program, args)?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(command_error(program, &output)))
}

pub(super) fn decode_output(bytes: &[u8]) -> String {
    #[cfg(windows)]
    {
        crate::platform::decode_oem(bytes)
    }
    #[cfg(not(windows))]
    {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

pub(super) fn command_error(program: &str, output: &Output) -> String {
    let stderr = decode_output(&output.stderr);
    let stderr = stderr.trim();
    if !stderr.is_empty() {
        return stderr.to_owned();
    }
    let stdout = decode_output(&output.stdout);
    let stdout = stdout.trim();
    if !stdout.is_empty() {
        return stdout.to_owned();
    }
    format!("{program} exited with status {}", output.status)
}

pub(super) fn find_guid(output: &str) -> Option<&str> {
    output
        .split(|ch: char| ch.is_whitespace() || matches!(ch, '{' | '}' | '(' | ')'))
        .find(|token| is_guid(token))
}

fn is_guid(token: &str) -> bool {
    let bytes = token.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(idx, &byte)| match idx {
        8 | 13 | 18 | 23 => byte == b'-',
        _ => byte.is_ascii_hexdigit(),
    })
}
