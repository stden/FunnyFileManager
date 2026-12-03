//! Purpose: Provides the tiny binary entrypoint that starts the library application.
//!
use std::io;
use std::process::ExitCode;

#[expect(
    clippy::print_stderr,
    reason = "the binary's only error channel: `run` has already restored the terminal"
)]
fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    // A command that needs no terminal runs and exits before the TUI starts.
    if let Some(leftover_args) = funny_file_manager::leftovers::arguments(&args) {
        return funny_file_manager::leftovers::run_cli(
            leftover_args,
            &mut io::stdout().lock(),
            &mut io::stderr().lock(),
        );
    }
    // A failed start is a diagnosis, not a crash: one readable line on stderr
    // and a non-zero status, never a panic carrying a Debug-formatted io::Error.
    if let Err(error) = funny_file_manager::run() {
        eprintln!("ffm: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
