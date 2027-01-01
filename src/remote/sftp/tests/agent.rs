//! An SSH agent that does not answer must not hold the connection forever.

use super::super::{authenticate, ops::SSH2_CLIENT_OPS};
use super::session::{fixture_session, restore_env};
use crate::models::Auth;
use crate::remote::{Credentials, RemoteError};
use std::os::unix::net::UnixListener;
use std::sync::mpsc;
use std::time::Duration;

/// Ask the agent listening at `socket`, in the environment of this process.
fn ask(socket: &std::path::Path) -> Option<Result<(), RemoteError>> {
    let _lock = crate::test_support::env_lock();
    let previous = std::env::var_os("SSH_AUTH_SOCK");
    std::env::set_var("SSH_AUTH_SOCK", socket);
    let (sender, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let ssh = ssh2::Session::new().expect("ssh2 session");
        ssh.set_timeout(1_000);
        let session = fixture_session(Auth::Agent);
        let credentials = Credentials::default();
        drop(sender.send(authenticate(
            &SSH2_CLIENT_OPS,
            &ssh,
            &session,
            &credentials,
            "u",
        )));
    });
    // The defect is a call that never returns, so only a deadline can show it.
    let answer = answer.recv_timeout(Duration::from_secs(12)).ok();
    restore_env("SSH_AUTH_SOCK", previous);
    answer
}

#[test]
fn a_silent_agent_is_given_up() {
    let dir = tempfile::tempdir().expect("socket folder");
    let socket = dir.path().join("agent");
    let _silent = UnixListener::bind(&socket).expect("a listener that never answers");
    let answer = ask(&socket).expect("the connection waits for the agent forever");
    assert_eq!(
        answer,
        Err(RemoteError::Failed("the SSH agent does not answer"))
    );
}

/// Whatever else is wrong with the agent is for libssh2 to report.
#[test]
fn an_agent_that_answers_or_is_gone_passes_the_check() {
    use super::super::agent;
    use std::io::{Read, Write};

    let dir = tempfile::tempdir().expect("socket folder");
    let socket = dir.path().join("agent");
    let listener = UnixListener::bind(&socket).expect("an agent");
    let served = std::thread::spawn(move || {
        let (mut client, _) = listener.accept().expect("the check");
        let mut request = [0; 5];
        client.read_exact(&mut request).expect("a request");
        // SSH_AGENT_IDENTITIES_ANSWER with no keys.
        client
            .write_all(&[0, 0, 0, 5, 12, 0, 0, 0, 0])
            .expect("an answer");
        request
    });
    let patience = Duration::from_secs(5);
    assert_eq!(agent::ask(&socket, patience), Ok(()));
    assert_eq!(served.join().expect("agent"), [0, 0, 0, 1, 11]);
    assert_eq!(agent::ask(&dir.path().join("none"), patience), Ok(()));

    let _lock = crate::test_support::env_lock();
    let previous = std::env::var_os("SSH_AUTH_SOCK");
    std::env::remove_var("SSH_AUTH_SOCK");
    assert_eq!(agent::check(), Ok(()));
    restore_env("SSH_AUTH_SOCK", previous);
}
