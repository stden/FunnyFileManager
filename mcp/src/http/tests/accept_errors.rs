use std::sync::Mutex;

use tracing::instrument::WithSubscriber as _;

use super::*;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A datagram socket posing as a listener: it becomes readable, but every accept on it fails.
fn failing_listener() -> TcpListener {
    #[cfg(unix)]
    use std::os::fd::OwnedFd as Handle;
    #[cfg(windows)]
    use std::os::windows::io::OwnedSocket as Handle;

    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_nonblocking(true).unwrap();
    socket
        .send_to(b"wake", socket.local_addr().unwrap())
        .unwrap();
    TcpListener::from_std(std::net::TcpListener::from(Handle::from(socket))).unwrap()
}

fn config() -> HttpConfig {
    HttpConfig {
        addr: "127.0.0.1:0".parse().unwrap(),
        stateless: true,
        ..HttpConfig::default()
    }
}

fn rw_server(dir: &TempDir) -> FfmServer {
    FfmServer::with_config(
        dir.path().to_path_buf(),
        WriteAccess::ReadWrite,
        KdbxAccess::Disabled,
    )
}

#[tokio::test]
async fn accept_errors_are_logged_and_the_server_still_shuts_down_cleanly() {
    let dir = TempDir::new().unwrap();
    let listener = failing_listener();
    let log = Log::default();
    let sink = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || sink.clone())
        .finish();
    let cancel = CancellationToken::new();
    let task = tokio::spawn(
        serve_listener(rw_server(&dir), config(), listener, cancel.clone())
            .with_subscriber(subscriber),
    );
    let logged = || String::from_utf8_lossy(&log.0.lock().unwrap()).contains("accept error");
    tokio::time::timeout(Duration::from_secs(10), async {
        while !logged() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("accept error is logged");
    cancel.cancel();
    task.await.unwrap().unwrap();
}
