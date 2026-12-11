//! Purpose: Verify `disable`, `prefer`, `require`, and `verify-full` against
//! plaintext-only and TLS PostgreSQL loopback peers.

use super::super::connect;
use super::super::tls::RustlsMakeTls;
use super::tls_fixture::{test_roots, TlsPgServer};
use crate::models::database::PgSslMode;
use crate::ops::database::test_server::from_url;
use crate::ops::database::tests::pg_wire;
use crate::ops::database::DbError;
use postgres::config::SslMode;
use postgres::Config;

#[test]
fn plaintext_peer_allows_prefer_and_disable_but_rejects_require_and_verify_full() {
    let server = from_url(pg_wire::url());
    let mut disable = server.endpoint.clone();
    disable.sslmode = PgSslMode::Disable;
    assert!(connect(&disable, server.password.as_deref()).is_ok());

    let mut prefer = server.endpoint.clone();
    prefer.sslmode = PgSslMode::Prefer;
    assert!(connect(&prefer, server.password.as_deref()).is_ok());

    for mode in [PgSslMode::Require, PgSslMode::VerifyFull] {
        let mut strict = server.endpoint.clone();
        strict.sslmode = mode;
        assert!(
            matches!(
                connect(&strict, server.password.as_deref()),
                Err(DbError::Driver(_))
            ),
            "{mode:?} must reject plaintext-only peer"
        );
    }
}

#[test]
fn require_accepts_self_signed_tls_while_default_verify_full_rejects_it() {
    let server = TlsPgServer::start();
    let mut endpoint = crate::ops::database::fixtures::closed_port();
    endpoint.host = "127.0.0.1".to_owned();
    endpoint.port = server.port;
    endpoint.sslmode = PgSslMode::Require;
    assert!(connect(&endpoint, None).is_ok());
    server.finish();

    let server = TlsPgServer::start();
    endpoint.port = server.port;
    endpoint.sslmode = PgSslMode::VerifyFull;
    assert!(matches!(connect(&endpoint, None), Err(DbError::Driver(_))));
    server.finish();
}

#[test]
fn verify_full_succeeds_with_matching_root_and_rejects_hostname_mismatch() {
    let server = TlsPgServer::start();
    let mut cfg = Config::new();
    cfg.host("127.0.0.1")
        .port(server.port)
        .dbname("postgres")
        .user("postgres")
        .ssl_mode(SslMode::Require);
    let tls = RustlsMakeTls::with_roots(PgSslMode::VerifyFull, test_roots()).expect("roots");
    assert!(cfg.connect(tls).is_ok());
    server.finish();

    let server = TlsPgServer::start();
    let mut mismatch = Config::new();
    mismatch
        .host("wrong.invalid")
        .hostaddr(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
        .port(server.port)
        .dbname("postgres")
        .user("postgres")
        .ssl_mode(SslMode::Require);
    let tls = RustlsMakeTls::with_roots(PgSslMode::VerifyFull, test_roots()).expect("roots");
    assert!(mismatch.connect(tls).is_err());
    server.finish();
}
