//! Purpose: Sessions end on their own, their children are waited for, and
//! their identifiers cannot be guessed.

use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const READY: &str = "{\"ok\":true,\"result\":{\"protocol_version\":1,\"state\":{}}}\n";
const RESULT: &str = "{\"ok\":true,\"result\":{}}\n";

/// A peer that answers every request with `reply` after `delay` (virtual time).
async fn peer(stream: tokio::io::DuplexStream, reply: &'static str, delay: Duration) {
    let (reader, mut writer) = tokio::io::split(stream);
    writer.write_all(READY.as_bytes()).await.unwrap();
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(_)) = lines.next_line().await {
        tokio::time::sleep(delay).await;
        if writer.write_all(reply.as_bytes()).await.is_err() {
            break;
        }
    }
}

fn connection(reply: &'static str, delay: Duration) -> Connection {
    let (client, server) = tokio::io::duplex(4096);
    tokio::spawn(peer(server, reply, delay));
    let (read, write) = tokio::io::split(client);
    Connection::from_io(read, write)
}

/// Talks over an in-memory pipe, and owns a real process that never exits by itself.
#[cfg(unix)]
struct ProcessLauncher {
    reply: &'static str,
    pids: std::sync::Mutex<Vec<u32>>,
}

#[cfg(unix)]
impl launch::Launcher for ProcessLauncher {
    fn launch(&self, _: &Path, _: Size, _: Profile) -> Result<Connection, Error> {
        let child = tokio::process::Command::new("sleep")
            .arg("600")
            .kill_on_drop(true)
            .spawn()?;
        self.pids.lock().unwrap().push(child.id().unwrap());
        let mut connection = connection(self.reply, Duration::ZERO);
        connection.child = Some(child);
        Ok(connection)
    }
}

/// A zombie still answers signal 0: only a waited-for child does not.
#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    let pid = rustix::process::Pid::from_raw(i32::try_from(pid).unwrap()).unwrap();
    rustix::process::test_kill_process(pid).is_ok()
}

#[cfg(unix)]
fn process_manager(reply: &'static str) -> (Arc<ProcessLauncher>, SessionManager) {
    let launcher = Arc::new(ProcessLauncher {
        reply,
        pids: std::sync::Mutex::default(),
    });
    let shared: Arc<dyn launch::Launcher> = Arc::<ProcessLauncher>::clone(&launcher);
    let manager = SessionManager::with_launcher(shared);
    (launcher, manager)
}

async fn start(manager: &SessionManager) -> Result<Started, Error> {
    let size = Size::new(80, 24).unwrap();
    manager.start(Path::new("."), size, Profile::Isolated).await
}

#[cfg(unix)]
#[tokio::test(start_paused = true)]
async fn an_abandoned_session_expires_and_its_child_is_waited_for() {
    let (launcher, manager) = process_manager(RESULT);
    start(&manager).await.unwrap();
    // Virtual time gets past the idle limit at once.
    tokio::time::sleep(Duration::from_hours(1)).await;
    // The child is a real process and exits in real time: a paused clock would
    // jump over that wait. This one deadline only keeps a defect from hanging.
    tokio::time::resume();
    let all = timeout(Duration::from_secs(10), manager.capacity.acquire_many(4)).await;
    assert!(all.is_ok(), "the abandoned session still holds its slot");
    drop(all);
    assert!(manager.sessions.lock().await.is_empty());
    let pid = launcher.pids.lock().unwrap()[0];
    assert!(!process_exists(pid), "the child was not waited for");
    drop(manager);
}

#[cfg(unix)]
#[tokio::test]
async fn a_broken_transport_waits_for_its_child() {
    let (launcher, manager) = process_manager("garbage\n");
    let id = start(&manager).await.unwrap().session_id;
    assert!(manager.request(&id, Request::State).await.is_err());
    let pid = launcher.pids.lock().unwrap()[0];
    assert!(!process_exists(pid), "the child was not waited for");
    drop(manager);
}

#[cfg(unix)]
#[tokio::test]
async fn closing_every_session_waits_for_every_child() {
    let (launcher, manager) = process_manager(RESULT);
    start(&manager).await.unwrap();
    start(&manager).await.unwrap();
    manager.close_all().await;
    assert!(manager.sessions.lock().await.is_empty());
    for pid in launcher.pids.lock().unwrap().iter() {
        assert!(!process_exists(*pid), "a child outlived the server");
    }
    drop(manager);
}

/// Answers the handshake and then `reply` to every request.
struct Ready(&'static str);

impl launch::Launcher for Ready {
    fn launch(&self, _: &Path, _: Size, _: Profile) -> Result<Connection, Error> {
        Ok(connection(self.0, Duration::ZERO))
    }
}

#[tokio::test(start_paused = true)]
async fn a_request_postpones_the_expiry_of_its_session() {
    let manager = SessionManager::with_launcher(Arc::new(Ready(RESULT)));
    let id = start(&manager).await.unwrap().session_id;
    tokio::time::sleep(IDLE_LIMIT.checked_sub(Duration::from_secs(1)).unwrap()).await;
    manager.request(&id, Request::State).await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert!(manager.sessions.lock().await.contains_key(&id));
    tokio::time::sleep(IDLE_LIMIT).await;
    assert!(manager.sessions.lock().await.is_empty());
    drop(manager);
}

#[tokio::test]
async fn a_session_that_fails_to_close_is_forgotten_all_the_same() {
    let manager = SessionManager::with_launcher(Arc::new(Ready("garbage\n")));
    start(&manager).await.unwrap();
    manager.close_all().await;
    assert!(manager.sessions.lock().await.is_empty());
    drop(manager);
}

#[tokio::test]
async fn session_identifiers_cannot_be_guessed_from_each_other() {
    let manager = SessionManager::with_launcher(Arc::new(Ready(RESULT)));
    let first = start(&manager).await.unwrap().session_id.0;
    let second = start(&manager).await.unwrap().session_id.0;
    let counted = |n: u32| format!("ffm-{}-{n}", std::process::id());
    assert!(
        !(1..100).any(|n| second == counted(n)),
        "predictable session id: {first}, {second}"
    );
    assert!(second.len() >= 32, "too short to be unguessable: {second}");
    drop(manager);
}

#[tokio::test(start_paused = true)]
async fn a_request_that_waited_for_the_connection_keeps_its_full_deadline() {
    let session = session(Some(connection(RESULT, Duration::from_secs(10)))).await;
    session
        .connection
        .lock()
        .await
        .as_mut()
        .unwrap()
        .handshake()
        .await
        .unwrap();
    let wait = Request::Wait { timeout_ms: 10_000 };
    let (first, second) = tokio::join!(session.request(&wait), session.request(&wait));
    first.unwrap();
    second.expect("the queued request was cut off by the first one's duration");
    drop(session);
}
