//! A real OpenSSH server in a container: every way to log in, the file
//! operations, and a server that stops answering.
//!
//! Runs only with `FFM_TEST_SFTP_DOCKER=1`; it needs a working `docker`.

mod container;

use std::time::{Duration, Instant};

use crate::models::{EntryKind, RemotePath};
use crate::remote::{connect_with, Credentials, RemoteError, RemoteFs, UnixMode, WriteMode};
use crate::values::session::{Auth, KeyFile, Session};
use container::Container;

fn enabled() -> bool {
    std::env::var("FFM_TEST_SFTP_DOCKER").as_deref() == Ok("1")
}

/// Accept the key of the throwaway server, as a user would once.
fn trusted(session: &Session, password: &str) -> Credentials {
    let mut credentials = Credentials {
        password: password.to_owned().into(),
        ..Credentials::default()
    };
    match connect_with(session, &credentials) {
        Err(RemoteError::HostKey(key)) => credentials.trusted_host_key = Some(key),
        Err(error) => panic!("expected an unknown host key: {error}"),
        Ok(_) => panic!("an unknown host was accepted"),
    }
    credentials
}

fn path(text: &str) -> RemotePath {
    RemotePath::parse(text).expect("remote path")
}

#[test]
fn a_password_a_key_and_an_agent_open_the_same_folder() {
    if !enabled() {
        return;
    }
    let server = Container::start();
    let mut session = server.session();
    let mut credentials = trusted(&session, container::PASSWORD);
    let work = |session: &Session, credentials: &Credentials| {
        let mut remote = connect_with(session, credentials).expect("logged in");
        round_trip(remote.as_mut());
    };
    session.auth = Auth::Password;
    work(&session, &credentials);

    credentials.password = String::new().into();
    let key = server.client_key();
    session.auth = Auth::KeyFile(KeyFile::new(&key.to_string_lossy()).expect("key"));
    work(&session, &credentials);

    session.auth = Auth::Agent;
    server.with_agent(|| work(&session, &credentials));
}

fn round_trip(remote: &mut dyn RemoteFs) {
    let (folder, file, moved) = (
        path("/data/work"),
        path("/data/work/a"),
        path("/data/work/b"),
    );
    remote.mkdir(&folder).expect("mkdir");
    // More than one 256 KiB write, so that the transfer spans many packets.
    let sent: Vec<u8> = (0..=250_u8).cycle().take(700_000).collect();
    let count = remote.upload(&file, &mut sent.as_slice(), WriteMode::CreateNew);
    assert_eq!(count, Ok(700_000));
    remote
        .chmod(&file, UnixMode::from_mode(0o640))
        .expect("chmod");
    remote.rename(&file, &moved).expect("rename");
    let facts = remote.stat(&moved).expect("stat");
    assert_eq!((facts.kind, facts.size.bytes()), (EntryKind::File, 700_000));
    let mut received = Vec::new();
    remote.download(&moved, &mut received).expect("download");
    assert!(received == sent, "the content changed on the way");
    let names: Vec<_> = remote.list(&folder).expect("list");
    assert!(names.iter().any(|entry| entry.name == "b"));
    remote.remove_file(&moved).expect("remove file");
    remote.rmdir(&folder).expect("remove folder");
    assert!(matches!(
        remote.stat(&folder),
        Err(RemoteError::NotFound(_))
    ));
}

#[test]
fn a_wrong_password_is_refused() {
    if !enabled() {
        return;
    }
    let server = Container::start();
    let mut session = server.session();
    session.auth = Auth::Password;
    let credentials = trusted(&session, "wrong");
    let refused = connect_with(&session, &credentials).err();
    assert_eq!(
        refused,
        Some(RemoteError::Failed("SSH authentication failed"))
    );
}

/// A frozen container keeps its connections open and answers nothing, as a
/// server behind a dead link does.
#[test]
fn a_server_that_stops_answering_ends_in_an_error() {
    if !enabled() {
        return;
    }
    let server = Container::start();
    let mut session = server.session();
    session.auth = Auth::Password;
    let credentials = trusted(&session, container::PASSWORD);
    let mut remote = connect_with(&session, &credentials).expect("password");
    server.freeze();
    let started = Instant::now();
    assert!(remote.list(&path("/data")).is_err(), "an open connection");
    assert!(connect_with(&session, &credentials).is_err(), "a new one");
    // Fifteen seconds of session timeout each, and room for a loaded machine.
    assert!(started.elapsed() < Duration::from_secs(60));
    server.thaw();
}
