//! Purpose: Cover `ChildTree` lifecycle and output-size error paths.

use super::*;

#[cfg(unix)]
fn status_cmd(succeed: bool) -> Command {
    Command::new(if succeed { "true" } else { "false" })
}

#[cfg(windows)]
fn status_cmd(succeed: bool) -> Command {
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", "exit", if succeed { "0" } else { "1" }]);
    cmd
}

#[test]
fn child_tree_finish_fails_when_called_twice_and_cancelled_run_stops_early() {
    let mut tree = ChildTree {
        child: None,
        #[cfg(windows)]
        job: None,
    };
    assert_eq!(tree.finish(), Err(InstallError::Worker));
    let stop = AtomicBool::new(true);
    let mut cmd = status_cmd(true);
    assert_eq!(run(&mut cmd, &stop), Err(InstallError::Cancelled));
    let mut bad = status_cmd(false);
    let stop = AtomicBool::new(false);
    assert_eq!(run(&mut bad, &stop), Err(InstallError::Command));
}

#[test]
fn check_output_size_rejects_oversized_stdout_and_stderr() {
    let big = tempfile::tempfile().unwrap();
    big.set_len(OUTPUT_LIMIT + 1).unwrap();
    let mut small = tempfile::tempfile().unwrap();
    assert_eq!(
        check_output_size(&big, &mut small),
        Err(InstallError::Command)
    );
    let mut big_err = tempfile::tempfile().unwrap();
    big_err.set_len(OUTPUT_LIMIT + 1).unwrap();
    let ok = tempfile::tempfile().unwrap();
    assert_eq!(
        check_output_size(&ok, &mut big_err),
        Err(InstallError::Command)
    );
}
