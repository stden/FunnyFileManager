use super::*;

fn connection(child: Child) -> Connection {
    let mut connection = Connection::from_io(tokio::io::empty(), tokio::io::sink());
    connection.child = Some(child);
    connection
}

fn hung_child() -> Child {
    #[cfg(unix)]
    {
        tokio::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap()
    }
    #[cfg(windows)]
    {
        tokio::process::Command::new("ping.exe")
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap()
    }
}

#[tokio::test(start_paused = true)]
async fn reaping_a_hung_child_kills_and_waits_for_it() {
    let mut connection = connection(hung_child());
    connection.reap().await;
    let child = connection.child.as_mut().unwrap();
    assert!(child.wait().await.is_ok());
    drop(connection);
}

#[tokio::test]
async fn killing_a_child_waits_for_it() {
    let mut connection = connection(hung_child());
    connection.kill().await;
    assert!(connection
        .child
        .as_mut()
        .unwrap()
        .try_wait()
        .unwrap()
        .is_some());
    drop(connection);
}

#[test]
fn log_kill_outcome_tolerates_already_stopped_error() {
    log_kill_outcome(Ok(()));
    log_kill_outcome(Err(std::io::Error::other("already exited")));
}

#[tokio::test]
async fn reaping_an_exiting_child_returns_without_killing_it() {
    #[cfg(unix)]
    let child = tokio::process::Command::new("true").spawn().unwrap();
    #[cfg(windows)]
    let child = tokio::process::Command::new("cmd.exe")
        .args(["/C", "exit", "0"])
        .spawn()
        .unwrap();
    let mut connection = connection(child);
    connection.reap().await;
    drop(connection);
}

#[cfg(unix)]
#[tokio::test]
async fn reaping_an_externally_reaped_child_tolerates_the_kernel_error() {
    use rustix::process::{waitpid, Pid, WaitOptions};
    let child = tokio::process::Command::new("true").spawn().unwrap();
    let pid = Pid::from_raw(i32::try_from(child.id().unwrap()).unwrap()).unwrap();
    assert!(waitpid(Some(pid), WaitOptions::empty()).unwrap().is_some());
    let mut connection = connection(child);
    connection.reap().await;
    assert!(connection.child.as_mut().unwrap().try_wait().is_err());
    drop(connection);
}

struct UnserializableRequest;

impl serde::Serialize for UnserializableRequest {
    fn serialize<S: serde::Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("cannot serialize"))
    }
}

#[test]
fn encode_frame_rejects_unserializable_values() {
    let error = encode_frame(&UnserializableRequest).unwrap_err();
    assert!(matches!(error, Error::Invalid(msg) if msg.contains("encode")));
}

struct FailingWrite;

impl AsyncWrite for FailingWrite {
    fn poll_write(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
        _buf: &[u8],
    ) -> std::task::Poll<Result<usize, std::io::Error>> {
        std::task::Poll::Ready(Err(std::io::Error::other("broken pipe")))
    }

    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), std::io::Error>> {
        std::task::Poll::Ready(Err(std::io::Error::other("flush failed")))
    }

    fn poll_shutdown(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), std::io::Error>> {
        std::task::Poll::Ready(Ok(()))
    }
}

#[tokio::test]
async fn broken_write_and_unexpected_eof_are_reported_as_errors() {
    let mut broken = Connection::from_io(tokio::io::empty(), FailingWrite);
    assert!(broken.exchange(&Request::State).await.is_err());

    let (client, peer) = tokio::io::duplex(64);
    let (read, write) = tokio::io::split(client);
    drop(peer);
    let mut eof = Connection::from_io(read, write);
    assert!(eof.exchange(&Request::State).await.is_err());
    drop(eof);
}

struct FlushFailingWrite;

impl AsyncWrite for FlushFailingWrite {
    fn poll_write(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<Result<usize, std::io::Error>> {
        std::task::Poll::Ready(Ok(buf.len()))
    }

    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), std::io::Error>> {
        std::task::Poll::Ready(Err(std::io::Error::other("flush failed")))
    }

    fn poll_shutdown(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), std::io::Error>> {
        std::task::Poll::Ready(Ok(()))
    }
}

#[tokio::test]
async fn handshake_and_flush_errors_are_propagated() {
    let mut eof = Connection::from_io(tokio::io::empty(), tokio::io::sink());
    assert!(eof.handshake().await.is_err());
    drop(eof);

    let err_frame: &'static [u8] = b"{\"ok\":false,\"error\":{\"code\":\"E\",\"message\":\"M\"}}\n";
    let mut rejected = Connection::from_io(err_frame, tokio::io::sink());
    assert!(rejected.handshake().await.is_err());
    drop(rejected);

    let mut bad_flush = Connection::from_io(tokio::io::empty(), FlushFailingWrite);
    assert!(bad_flush.exchange(&Request::State).await.is_err());
    drop(bad_flush);
}
