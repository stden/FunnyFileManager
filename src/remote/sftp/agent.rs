//! Purpose: Ask whether the SSH agent answers before libssh2 talks to it.
//!
//! libssh2 reads the agent's socket without any limit: the session timeout
//! covers the server only. An agent that accepts a connection and stays silent
//! would hold the connecting thread for good.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use crate::remote::RemoteError;

/// An agent lists its keys at once. Only signing may wait for a person, and
/// that is not asked here.
const PATIENCE: Duration = Duration::from_secs(5);
/// `SSH_AGENTC_REQUEST_IDENTITIES`, a message of one byte.
const LIST_KEYS: [u8; 5] = [0, 0, 0, 1, 11];

/// `Err` only when the agent keeps silent. A missing or broken one is left to
/// libssh2, which reports it at once.
pub(super) fn check() -> Result<(), RemoteError> {
    std::env::var_os("SSH_AUTH_SOCK").map_or(Ok(()), |socket| ask(Path::new(&socket), PATIENCE))
}

pub(super) fn ask(socket: &Path, patience: Duration) -> Result<(), RemoteError> {
    let mut length = [0; 4];
    let answer = UnixStream::connect(socket).and_then(|mut agent| {
        agent.set_read_timeout(Some(patience))?;
        agent.set_write_timeout(Some(patience))?;
        agent.write_all(&LIST_KEYS)?;
        agent.read_exact(&mut length)
    });
    match answer {
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            Err(RemoteError::Failed("the SSH agent does not answer"))
        }
        _ => Ok(()),
    }
}
