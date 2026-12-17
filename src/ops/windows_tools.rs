//! Purpose: Shared Windows system-tool execution and GUID parsing.

#[cfg(windows)]
use std::{
    io,
    os::windows::process::CommandExt,
    process::{Command, Output, Stdio},
};
#[cfg(windows)]
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

#[cfg(windows)]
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

/// Runs a system tool from the Windows system directory with no console window.
#[cfg(windows)]
pub(super) fn run_system(program: &str, args: &[&str]) -> io::Result<Output> {
    let executable = crate::platform::system_directory()?.join(program);
    Command::new(executable)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
}

#[cfg(windows)]
pub(super) fn command_error(program: &str, output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if !stderr.is_empty() {
        return stderr;
    }
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if !stdout.is_empty() {
        return stdout;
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
