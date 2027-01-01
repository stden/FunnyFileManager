//! Purpose: One child session: its connection, its deadlines and its end.

use super::{Connection, Error, Request, SessionId, Sessions, IDLE_LIMIT, RESPONSE_TIMEOUT};
use serde_json::Value;
use std::sync::{Arc, PoisonError, Weak};
use tokio::sync::{Mutex, OwnedSemaphorePermit};
use tokio::time::{sleep_until, timeout, Instant};
use tokio_util::sync::{CancellationToken, DropGuard};

pub(in crate::automation) struct Session {
    pub(super) connection: Mutex<Option<Connection>>,
    last_used: std::sync::Mutex<Instant>,
    /// Cancelled when the session is dropped, which ends its idle watcher.
    gone: CancellationToken,
    _cancel_on_drop: DropGuard,
    _permit: OwnedSemaphorePermit,
}

impl Session {
    pub(super) fn new(connection: Connection, permit: OwnedSemaphorePermit) -> Self {
        Self::holding(Some(connection), permit)
    }

    pub(super) fn holding(connection: Option<Connection>, permit: OwnedSemaphorePermit) -> Self {
        let token = CancellationToken::new();
        Self {
            connection: Mutex::new(connection),
            last_used: std::sync::Mutex::new(Instant::now()),
            gone: token.clone(),
            _cancel_on_drop: token.drop_guard(),
            _permit: permit,
        }
    }

    pub(super) fn touch(&self) {
        *self
            .last_used
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Instant::now();
    }

    fn idle_deadline(&self) -> Instant {
        let last = *self
            .last_used
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        last + IDLE_LIMIT
    }

    pub(super) async fn request(&self, request: &Request) -> Result<Value, Error> {
        let mut guard = timeout(RESPONSE_TIMEOUT, self.connection.lock())
            .await
            .map_err(|_deadline| Error::Application {
                code: "busy".to_owned(),
                message: "another session request is still running".to_owned(),
            })?;
        let connection = guard.as_mut().ok_or(Error::UnknownSession)?;
        // The child's time to answer starts now, not while queued behind others.
        let result = timeout(RESPONSE_TIMEOUT, connection.exchange(request))
            .await
            .unwrap_or(Err(Error::Timeout));
        if result.as_ref().is_err_and(Error::is_fatal) {
            connection.kill().await;
            *guard = None;
        }
        drop(guard);
        result
    }

    /// Ask the child to close, then wait until it has gone.
    pub(super) async fn retire(&self) -> Result<Value, Error> {
        let result = self.request(&Request::Close).await;
        let mut guard = timeout(RESPONSE_TIMEOUT, self.connection.lock())
            .await
            .map_err(|_deadline| Error::Timeout)?;
        if let Some(mut connection) = guard.take() {
            connection.reap().await;
        }
        drop(guard);
        result
    }

    pub(super) async fn retire_quietly(&self) {
        if let Err(error) = self.retire().await {
            tracing::debug!(%error, "FFM session did not close cleanly");
        }
    }
}

/// Retire the session once no request has used it for [`IDLE_LIMIT`].
pub(super) fn expire_when_idle(
    sessions: Weak<Sessions>,
    id: SessionId,
    session: &Arc<Session>,
) -> impl std::future::Future<Output = Option<()>> + Send + 'static {
    let gone = session.gone.clone();
    let session = Arc::downgrade(session);
    async move {
        loop {
            let deadline = session.upgrade()?.idle_deadline();
            // Nothing announces that a client will not come back: only a
            // deadline can, and `gone` ends the wait when the session does.
            tokio::select! {
                () = gone.cancelled() => return None,
                () = sleep_until(deadline) => {}
            }
            let (map, live) = (sessions.upgrade()?, session.upgrade()?);
            let mut map = map.lock().await;
            // A request made during the wait has moved the deadline.
            if Instant::now() >= live.idle_deadline() {
                map.remove(&id);
                drop(map);
                live.retire_quietly().await;
                return Some(());
            }
        }
    }
}
