//! Purpose: Share session ownership across server clones, retire broken children
//! and expire sessions nobody comes back to.

use super::{connection::Connection, launch, Error, Profile, Request, SessionId, Size, Started};
use rmcp::transport::common::server_side_http::session_id as random_id;
use serde_json::Value;
use session::Session;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Semaphore};
use tokio::time::timeout;

mod session;
#[cfg(test)]
mod tests;

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(15);
/// A session without a request for this long belongs to a client that left.
const IDLE_LIMIT: Duration = Duration::from_mins(15);

type Sessions = Mutex<BTreeMap<SessionId, Arc<Session>>>;

pub struct SessionManager {
    pub(super) sessions: Arc<Sessions>,
    launcher: Arc<dyn launch::Launcher>,
    capacity: Arc<Semaphore>,
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::with_launcher(Arc::new(launch::BinaryLauncher(OsString::from("ffm"))))
    }
}

impl std::fmt::Debug for SessionManager {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SessionManager")
            .finish_non_exhaustive()
    }
}

impl SessionManager {
    pub(crate) fn from_environment() -> Self {
        let binary =
            std::env::var_os("FFM_MCP_FFM_BINARY").unwrap_or_else(|| OsString::from("ffm"));
        Self::with_launcher(Arc::new(launch::BinaryLauncher(binary)))
    }

    pub(crate) fn with_launcher(launcher: Arc<dyn launch::Launcher>) -> Self {
        Self {
            sessions: Arc::default(),
            launcher,
            capacity: Arc::new(Semaphore::new(4)),
        }
    }

    pub(crate) async fn start(
        &self,
        root: &Path,
        size: Size,
        profile: Profile,
    ) -> Result<Started, Error> {
        let permit = Arc::clone(&self.capacity)
            .try_acquire_owned()
            .map_err(|_capacity| Error::SessionLimit)?;
        let mut connection = self.launcher.launch(root, size, profile)?;
        let handshake = timeout(Duration::from_secs(5), connection.handshake()).await;
        let state = match handshake.unwrap_or(Err(Error::Timeout)) {
            Ok(state) => state,
            Err(error) => {
                connection.kill().await;
                return Err(error);
            }
        };
        // Random, not counted: whoever holds the identifier drives the session,
        // and HTTP clients share one manager.
        let session_id = SessionId(format!("ffm-{}", random_id()));
        let session = Arc::new(Session::new(connection, permit));
        self.sessions
            .lock()
            .await
            .insert(session_id.clone(), Arc::clone(&session));
        tokio::spawn(session::expire_when_idle(
            Arc::downgrade(&self.sessions),
            session_id.clone(),
            &session,
        ));
        Ok(Started {
            session_id,
            protocol_version: 1,
            state,
        })
    }

    /// Close every session and wait for its child: the server is stopping.
    pub(crate) async fn close_all(&self) {
        let all = std::mem::take(&mut *self.sessions.lock().await);
        for session in all.into_values() {
            session.retire_quietly().await;
        }
    }

    /// The session, marked as in use while the map is still locked.
    async fn find(&self, id: &SessionId) -> Result<Arc<Session>, Error> {
        let sessions = self.sessions.lock().await;
        let session = sessions.get(id).cloned().ok_or(Error::UnknownSession)?;
        session.touch();
        drop(sessions);
        Ok(session)
    }

    pub(crate) async fn request(&self, id: &SessionId, request: Request) -> Result<Value, Error> {
        let session = self.find(id).await?;
        let result = session.request(&request).await;
        session.touch();
        drop(session);
        if result.as_ref().is_err_and(Error::is_fatal) {
            self.sessions.lock().await.remove(id);
        }
        result
    }

    pub(crate) async fn close(&self, id: &SessionId) -> Result<Value, Error> {
        let session = self
            .sessions
            .lock()
            .await
            .remove(id)
            .ok_or(Error::UnknownSession)?;
        session.retire().await
    }
}
