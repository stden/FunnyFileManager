//! Purpose: One line libssh2 cannot parse must not block every host, while the
//! verification itself stays as strict: a broken record of this host, a changed
//! key and a revoked key are all refused.

use base64::Engine;
use ssh2::CheckResult;
use std::fs;

use super::super::ops::SSH2_CLIENT_OPS;

const KEY: &[u8] = &[7; 51];
const OTHER: &[u8] = &[9; 51];

fn record(hosts: &str, key: &[u8]) -> String {
    let key = base64::engine::general_purpose::STANDARD.encode(key);
    format!("{hosts} ssh-ed25519 {key}")
}

/// Load `text` and check `server` offering `KEY`; `None` is a refused file.
fn check(text: &str) -> Option<CheckResult> {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let path = temp.path().join("known_hosts");
    fs::write(&path, text).expect("known_hosts");
    let ssh = ssh2::Session::new().expect("SSH session");
    let mut hosts = (SSH2_CLIENT_OPS.known_hosts)(&ssh).expect("known_hosts");
    (SSH2_CLIENT_OPS.read_known_hosts)(&mut hosts, &path, "server", 22, KEY).ok()?;
    Some((SSH2_CLIENT_OPS.check_port)(&hosts, "server", 22, KEY))
}

#[test]
fn lines_libssh2_cannot_parse_do_not_hide_the_other_records() {
    let good = record("server", KEY);
    for (what, other) in [
        ("short key", "elsewhere ssh-ed25519 short".to_owned()),
        ("no key", "just-a-word".to_owned()),
        ("long comment", format!("# {}", "x".repeat(5000))),
        ("cert authority", record("@cert-authority *", OTHER)),
    ] {
        let text = format!("{other}\n{good}\n");
        assert!(matches!(check(&text), Some(CheckResult::Match)), "{what}");
    }
    let crlf = format!("\r\n{good}\r\n\r\n");
    assert!(matches!(check(&crlf), Some(CheckResult::Match)), "CRLF");
}

#[test]
fn skipping_lines_does_not_weaken_the_verification() {
    let changed = format!("broken\n{}\n", record("server", OTHER));
    assert!(matches!(check(&changed), Some(CheckResult::Mismatch)));
    assert!(check("server ssh-ed25519 short\n").is_none(), "own record");
    assert!(
        check("a,[server]:22 ssh-ed25519 short\n").is_none(),
        "listed"
    );
}

#[test]
fn a_revoked_key_is_refused_even_when_it_is_also_listed() {
    let text = format!("{}\n{}\n", record("server", KEY), record("@revoked *", KEY));
    assert!(check(&text).is_none());
}

#[test]
fn a_known_hosts_that_cannot_be_read_is_refused() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let ssh = ssh2::Session::new().expect("SSH session");
    let mut hosts = (SSH2_CLIENT_OPS.known_hosts)(&ssh).expect("known_hosts");
    let load = SSH2_CLIENT_OPS.read_known_hosts;
    assert!(load(&mut hosts, temp.path(), "server", 22, KEY).is_err());
}
