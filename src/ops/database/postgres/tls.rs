//! Purpose: `tokio-postgres` TLS connector backed by `tokio-rustls` + `webpki-root-certs`.

use std::future::Future;
use std::io;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio_postgres::tls::{ChannelBinding, MakeTlsConnect, TlsConnect};
use tokio_rustls::client::TlsStream as RustlsStream;
use tokio_rustls::rustls::crypto::aws_lc_rs;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

use super::channel_binding::end_point_hash;
use super::verifier::NoCaVerify;
use super::DbError;
use crate::models::database::PgSslMode;

pub(super) struct RustlsMakeTls {
    config: Arc<ClientConfig>,
    verify_full: bool,
}

impl RustlsMakeTls {
    /// Trusts the CA file `root_cert` when one is named, else the public CAs.
    pub(super) fn for_endpoint(
        sslmode: PgSslMode,
        root_cert: Option<&Path>,
    ) -> Result<Self, DbError> {
        let roots = match root_cert {
            Some(path) => roots_from(path)?,
            None => default_roots(),
        };
        Self::with_roots(sslmode, roots)
    }

    pub(super) fn with_roots(sslmode: PgSslMode, roots: RootCertStore) -> Result<Self, DbError> {
        Self::with_provider(sslmode, roots, aws_lc_rs::default_provider())
    }

    pub(super) fn with_provider(
        sslmode: PgSslMode,
        roots: RootCertStore,
        provider: tokio_rustls::rustls::crypto::CryptoProvider,
    ) -> Result<Self, DbError> {
        let builder = ClientConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .map_err(|err| DbError::Driver(format!("PostgreSQL TLS setup failed: {err}")))?;
        let verify_full = matches!(sslmode, PgSslMode::VerifyFull);
        let config = if verify_full {
            builder.with_root_certificates(roots).with_no_client_auth()
        } else {
            builder
                .dangerous()
                .with_custom_certificate_verifier(NoCaVerify::arc())
                .with_no_client_auth()
        };
        Ok(Self {
            config: Arc::new(config),
            verify_full,
        })
    }
}

fn default_roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(webpki_root_certs::TLS_SERVER_ROOT_CERTS.iter().cloned());
    roots
}

/// The certificates of the PEM file `path`, and no others.
fn roots_from(path: &Path) -> Result<RootCertStore, DbError> {
    let refused = |why: String| DbError::Driver(format!("PostgreSQL TLS setup failed: {why}"));
    let pem = crate::fileload::read_small_file(path, "sslrootcert")
        .map_err(|error| refused(error.to_string()))?;
    let mut roots = RootCertStore::empty();
    for certificate in CertificateDer::pem_slice_iter(pem.as_bytes()) {
        let certificate = certificate.map_err(|error| refused(format!("sslrootcert: {error}")))?;
        roots
            .add(certificate)
            .map_err(|error| refused(format!("sslrootcert: {error}")))?;
    }
    if roots.is_empty() {
        return Err(refused("sslrootcert holds no certificate".to_owned()));
    }
    Ok(roots)
}

impl<S> MakeTlsConnect<S> for RustlsMakeTls
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    type Stream = PgTlsStream<S>;
    type TlsConnect = RustlsConnect;
    type Error = io::Error;

    fn make_tls_connect(&mut self, domain: &str) -> Result<Self::TlsConnect, Self::Error> {
        let name = ServerName::try_from(domain.to_owned());
        let server_name = if self.verify_full {
            name
        } else {
            name.or_else(|_| ServerName::try_from("localhost"))
        }
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))?;
        Ok(RustlsConnect {
            connector: TlsConnector::from(Arc::clone(&self.config)),
            server_name,
        })
    }
}

pub(super) struct RustlsConnect {
    connector: TlsConnector,
    server_name: ServerName<'static>,
}

type ConnectFuture<S> = Pin<Box<dyn Future<Output = io::Result<PgTlsStream<S>>> + Send>>;

impl<S> TlsConnect<S> for RustlsConnect
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    type Stream = PgTlsStream<S>;
    type Error = io::Error;
    type Future = ConnectFuture<S>;

    fn connect(self, stream: S) -> Self::Future {
        Box::pin(async move {
            let tls = self.connector.connect(self.server_name, stream).await?;
            Ok(PgTlsStream(tls))
        })
    }
}

pub(super) struct PgTlsStream<S>(RustlsStream<S>);

impl<S> tokio_postgres::tls::TlsStream for PgTlsStream<S>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    fn channel_binding(&self) -> ChannelBinding {
        self.0
            .get_ref()
            .1
            .peer_certificates()
            .and_then(|chain| chain.first())
            .map_or_else(ChannelBinding::none, |cert| {
                ChannelBinding::tls_server_end_point(end_point_hash(cert.as_ref()))
            })
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for PgTlsStream<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_read(cx, buf)
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncWrite for PgTlsStream<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}
