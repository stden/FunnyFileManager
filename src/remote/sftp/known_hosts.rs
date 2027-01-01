//! Purpose: Load OpenSSH `known_hosts` records into libssh2, one line at a time.
//!
//! libssh2's own file reader stops at the first line it cannot parse (a short
//! key, a blank CRLF line, anything over its 4 KiB buffer), which refused every
//! host. Here such a line is skipped, unless it names the host being checked:
//! then nothing is known about that host and the connection is refused.

use base64::Engine;
use ssh2::{ErrorCode, KnownHostFileKind, KnownHosts};
use std::path::Path;

use crate::fileload::{read_regular, Loaded};

/// Far beyond any real `known_hosts`.
const MAX_BYTES: u64 = 16 * 1024 * 1024;
/// libssh2's `LIBSSH2_ERROR_KNOWN_HOSTS`.
const REFUSED: ErrorCode = ErrorCode::Session(-46);

/// Load the records of `path` for a check of `host`:`port` offering `key`.
pub(super) fn read(
    hosts: &mut KnownHosts,
    path: &Path,
    host: &str,
    port: u16,
    key: &[u8],
) -> Result<u32, ssh2::Error> {
    let unreadable = || ssh2::Error::new(REFUSED, "cannot read known_hosts");
    let Ok(Loaded::Bytes(bytes)) = read_regular(path, MAX_BYTES) else {
        return Err(unreadable());
    };
    let offered = base64::engine::general_purpose::STANDARD.encode(key);
    let mut loaded = 0;
    for line in String::from_utf8_lossy(&bytes).lines() {
        let mut fields = line.split_ascii_whitespace();
        let Some(first) = fields.next().filter(|first| !first.starts_with('#')) else {
            continue;
        };
        match first {
            // libssh2 knows no markers: it would file these under a host named
            // like the marker. Certificates are not supported; a revoked key
            // is refused whatever hosts its line names.
            "@revoked" if fields.any(|field| field == offered) => {
                return Err(ssh2::Error::new(REFUSED, "the host key is revoked"));
            }
            "@revoked" | "@cert-authority" => {}
            _ => match hosts.read_str(line.trim(), KnownHostFileKind::OpenSSH) {
                Ok(()) => loaded += 1,
                Err(error) if names(first, host, port) => return Err(error),
                Err(_) => {}
            },
        }
    }
    Ok(loaded)
}

/// Whether the host list `field` spells out `host`, with or without `port`.
/// A hashed name cannot be told apart, so its broken line is only skipped: the
/// host is then unknown, which asks the user and never trusts silently.
fn names(field: &str, host: &str, port: u16) -> bool {
    let with_port = format!("[{host}]:{port}");
    field
        .split(',')
        .any(|name| name.eq_ignore_ascii_case(host) || name.eq_ignore_ascii_case(&with_port))
}
