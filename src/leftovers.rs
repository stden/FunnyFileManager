//! Purpose: Lists and deletes regenerable leftovers under the current directory:
//! caches, coverage profiles and, when asked, cargo's `target/` directory.
//!
//! Entry point: `ffm --cleanup-leftovers [--apply] [--target]`. A plain run only lists.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

mod scan;
mod size;

#[cfg(test)]
mod tests;

/// The first argument that selects this command.
pub const FLAG: &str = "--cleanup-leftovers";

const USAGE: &str = "usage: ffm --cleanup-leftovers [--apply] [--target]";

/// Whether `args` start with [`FLAG`]; returns the arguments after it.
pub fn arguments(args: &[OsString]) -> Option<&[OsString]> {
    let (first, remaining) = args.split_first()?;
    (first == FLAG).then_some(remaining)
}

/// Whether the command deletes anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// List the leftovers and their sizes, delete nothing.
    DryRun,
    /// Delete the leftovers.
    Apply,
}

/// What the command was asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Options {
    pub(crate) mode: Mode,
    pub(crate) include_target: bool,
}

/// Reads `--apply` and `--target` from the arguments after [`FLAG`], in any order.
pub(crate) fn parse(args: &[OsString]) -> Result<Options, String> {
    let mut options = Options {
        mode: Mode::DryRun,
        include_target: false,
    };
    for arg in args {
        match arg.to_str() {
            Some("--apply") => options.mode = Mode::Apply,
            Some("--target") => options.include_target = true,
            _ => return Err(format!("unknown option: {}", arg.to_string_lossy())),
        }
    }
    Ok(options)
}

/// Lists the leftovers under `root` and, with [`Mode::Apply`], deletes them.
pub(crate) fn run_in(root: &Path, options: Options, out: &mut impl Write) -> io::Result<()> {
    let leftovers = scan::find(root, options.include_target)?;
    let mut total_bytes = 0;
    for path in &leftovers {
        let bytes = size::size_of(path)?;
        total_bytes += bytes;
        let shown = path.strip_prefix(root).unwrap_or(path).display();
        writeln!(out, "{:>10}  {shown}", size::human_size(bytes))?;
    }
    let total = size::human_size(total_bytes);
    if options.mode == Mode::DryRun {
        return writeln!(
            out,
            "Dry run: {} paths, {total}. Pass --apply to delete them.",
            leftovers.len()
        );
    }
    for path in &leftovers {
        scan::remove(path)?;
    }
    writeln!(out, "Deleted {} paths, {total}.", leftovers.len())
}

/// Runs the command in the current directory with the arguments after [`FLAG`].
/// The listing goes to `out`; a usage error or a failure goes to `err`.
pub fn run_cli(args: &[OsString], out: &mut impl Write, err: &mut impl Write) -> ExitCode {
    let options = match parse(args) {
        Ok(options) => options,
        Err(message) => {
            drop(writeln!(err, "ffm: {message}\n{USAGE}"));
            return ExitCode::from(2);
        }
    };
    match std::env::current_dir().and_then(|root| run_in(&root, options, out)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            drop(writeln!(err, "ffm: {error}"));
            ExitCode::FAILURE
        }
    }
}
