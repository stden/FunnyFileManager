//! Purpose: Closing a language server never waits for a program it detached.

use super::*;
use std::time::Duration;

/// The helper leaves the server's process group, keeps its stdout and stderr,
/// and lives until somebody opens the FIFO. The server waits until the helper
/// has left the group before it exits.
const DETACHING_SERVER: &str = r#"
    use POSIX;
    pipe(my $ready, my $leaving);
    if (fork() == 0) {
        POSIX::setsid();
        close($leaving);
        open(my $release, "<", $ARGV[0]);
        exit 0;
    }
    close($leaving);
    <$ready>;
"#;

#[test]
fn closing_a_server_does_not_wait_for_a_detached_helper_holding_its_pipes() {
    let root = tempfile::TempDir::new().unwrap();
    let release = root.path().join("release");
    crate::test_support::make_fifo(&release).unwrap();
    let settings = ServerSettings {
        command: "perl".into(),
        args: vec![
            "-e".into(),
            DETACHING_SERVER.into(),
            release.display().to_string(),
        ],
        ..ServerSettings::default()
    };
    let mut process = Process::start(&settings, root.path()).unwrap();
    assert!(process.child.wait().unwrap().success());

    let (sender, closed) = mpsc::channel();
    let closing = thread::spawn(move || {
        drop(process);
        sender.send(()).unwrap();
    });
    // The bound only turns a hang into a failure: the helper outlives it.
    let outcome = closed.recv_timeout(Duration::from_secs(10));
    drop(std::fs::File::create(&release).unwrap());
    closing.join().unwrap();

    assert_eq!(outcome, Ok(()), "closing waited for the detached helper");
}

#[test]
fn a_dying_servers_last_stderr_and_message_are_still_delivered() {
    let root = tempfile::TempDir::new().unwrap();
    let settings = ServerSettings {
        command: "sh".into(),
        args: vec![
            "-c".into(),
            "printf 'Content-Length: 17\\r\\n\\r\\n{\"jsonrpc\":\"2.0\"}'
             echo \"error: 'rust-analyzer' is not installed for the toolchain 'x'\" >&2"
                .into(),
        ],
        ..ServerSettings::default()
    };
    let mut process = Process::start(&settings, root.path()).unwrap();
    assert!(process.child.wait().unwrap().success());

    let incoming = process.incoming.as_ref().unwrap();
    assert!(
        matches!(incoming.recv().unwrap(), Signal::Message(value) if value["jsonrpc"] == "2.0")
    );
    assert!(matches!(incoming.recv().unwrap(), Signal::Closed));
    let hint = process.take_toolchain_hint().expect("hint");
    assert!(
        hint.contains("rustup component add rust-analyzer"),
        "{hint}"
    );
}
