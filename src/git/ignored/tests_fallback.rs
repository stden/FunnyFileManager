//! Purpose: Subprocess failure and timeout fallback tests for git-ignore probing.

use std::process::Command;

use super::tests::repository;

#[test]
fn failed_spawn_and_hung_check_ignore_fall_back_cleanly() {
    let repo = repository();
    let invalid_dir = std::path::Path::new("bad\0dir");
    assert_eq!(
        super::ignored_names(
            invalid_dir,
            repo.path(),
            &repo.path().join(".git"),
            &[("a.log", false)]
        ),
        Vec::<String>::new()
    );

    #[cfg(unix)]
    let mut child = Command::new("sleep")
        .arg("10")
        .spawn()
        .expect("spawn sleep");
    #[cfg(windows)]
    let mut child = Command::new("ping.exe")
        .args(["-n", "6", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn ping");
    assert_eq!(
        super::wait_for_exit(&mut child, std::time::Duration::from_millis(20)),
        None
    );
}
