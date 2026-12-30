//! Purpose: Verify `disable`, `prefer`, `require`, and `verify-full` against
//! plaintext-only and TLS PostgreSQL loopback peers.

use super::super::connect;
use super::super::tls::RustlsMakeTls;
use super::tls_fixture::{test_ca_pem, test_roots, TlsPgServer};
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
    static TLS12: &[&tokio_rustls::rustls::SupportedProtocolVersion] =
        &[&tokio_rustls::rustls::version::TLS12];
    let mut endpoint = crate::ops::database::fixtures::closed_port();
    endpoint.host = "127.0.0.1".to_owned();
    endpoint.sslmode = PgSslMode::Require;
    for versions in [TLS12, tokio_rustls::rustls::DEFAULT_VERSIONS] {
        let server = TlsPgServer::with_tls(versions);
        endpoint.port = server.port;
        assert!(connect(&endpoint, None).is_ok());
        server.finish();
    }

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

#[test]
fn invalid_transport_configuration_reports_the_driver_error() {
    use tokio_postgres::tls::MakeTlsConnect;
    use tokio_rustls::rustls::crypto::aws_lc_rs;
    let mut provider = aws_lc_rs::default_provider();
    provider.cipher_suites.clear();
    assert!(matches!(
        RustlsMakeTls::with_provider(PgSslMode::VerifyFull, test_roots(), provider),
        Err(DbError::Driver(_))
    ));
    for (mode, accepted) in [(PgSslMode::Require, true), (PgSslMode::VerifyFull, false)] {
        let mut tls = RustlsMakeTls::for_endpoint(mode, None).unwrap();
        let connector = <RustlsMakeTls as MakeTlsConnect<tokio::net::TcpStream>>::make_tls_connect(
            &mut tls,
            "bad host name",
        );
        assert_eq!(connector.is_ok(), accepted);
    }
}

#[test]
fn a_verified_connection_supplies_its_certificate_for_channel_binding() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio_postgres::tls::{MakeTlsConnect, TlsConnect, TlsStream};
    let server = TlsPgServer::start();
    let mut maker = RustlsMakeTls::with_roots(PgSslMode::VerifyFull, test_roots()).unwrap();
    let connect =
        <RustlsMakeTls as MakeTlsConnect<TcpStream>>::make_tls_connect(&mut maker, "localhost")
            .unwrap();
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut socket = TcpStream::connect(("127.0.0.1", server.port))
            .await
            .unwrap();
        socket
            .write_all(&[0, 0, 0, 8, 4, 210, 22, 47])
            .await
            .unwrap();
        assert_eq!(socket.read_u8().await.unwrap(), b'S');
        let mut stream = connect.connect(socket).await.unwrap();
        let _binding = stream.channel_binding();
        stream.shutdown().await.unwrap();
    });
    server.finish();
}

#[test]
fn verify_full_trusts_the_ca_that_sslrootcert_names_and_reports_a_bad_file() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let ca = temp.path().join("ca.pem");
    std::fs::write(&ca, test_ca_pem()).expect("ca file");
    let mut endpoint = crate::ops::database::fixtures::closed_port();
    endpoint.host = "127.0.0.1".to_owned();
    endpoint.sslmode = PgSslMode::VerifyFull;
    endpoint.sslrootcert = Some(ca.clone());
    let server = TlsPgServer::start();
    endpoint.port = server.port;
    assert!(connect(&endpoint, None).is_ok());
    server.finish();

    std::fs::write(&ca, "no certificate here").expect("ca file");
    let error = connect(&endpoint, None).err().expect("an empty CA file");
    assert!(error.to_string().contains("no certificate"), "{error}");
    for body in ["!!!!", "AAAA"] {
        let pem = format!("-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n");
        std::fs::write(&ca, pem).expect("ca file");
        let error = connect(&endpoint, None).err().expect("a broken CA file");
        assert!(error.to_string().contains("sslrootcert"), "{error}");
    }
    endpoint.sslrootcert = Some(temp.path().join("absent.pem"));
    let error = connect(&endpoint, None).err().expect("a missing CA file");
    assert!(error.to_string().contains("sslrootcert"), "{error}");
}
