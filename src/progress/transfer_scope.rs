//! Purpose: Scope background transfer support to a session and cancellation to its worker.

use std::{
    cell::{Cell, RefCell},
    fmt, io,
    marker::PhantomData,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use super::{install, Installed, Painter};

thread_local! {
    static SESSION: Cell<bool> = const { Cell::new(false) };
    static CANCELLATION: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

pub struct SessionProgress {
    _screen: Installed,
    previous: bool,
    thread: PhantomData<Rc<()>>,
}

impl Drop for SessionProgress {
    fn drop(&mut self) {
        SESSION.set(self.previous);
    }
}

/// A session keeps ownership of terminal painting and cancellation input.
pub fn install_session(painter: Box<dyn Painter>) -> SessionProgress {
    SessionProgress {
        _screen: install(painter),
        previous: SESSION.replace(true),
        thread: PhantomData,
    }
}

pub fn background_transfers() -> bool {
    SESSION.get()
}

pub struct TransferScope {
    previous: Option<Arc<AtomicBool>>,
    thread: PhantomData<Rc<()>>,
}

impl Drop for TransferScope {
    fn drop(&mut self) {
        CANCELLATION.replace(self.previous.take());
    }
}

/// `None` defers cancellation during a step that must finish once started.
pub fn transfer_scope(cancelled: Option<Arc<AtomicBool>>) -> TransferScope {
    TransferScope {
        previous: CANCELLATION.replace(cancelled),
        thread: PhantomData,
    }
}

pub fn transfer_is_cancelled() -> bool {
    CANCELLATION.with_borrow(|scope| {
        scope
            .as_ref()
            .is_some_and(|cancelled| cancelled.load(Ordering::Relaxed))
    })
}

#[derive(Debug)]
struct Cancelled;

impl fmt::Display for Cancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("transfer cancelled")
    }
}

impl std::error::Error for Cancelled {}

pub fn transfer_checkpoint() -> io::Result<()> {
    if transfer_is_cancelled() {
        return Err(io::Error::new(io::ErrorKind::Interrupted, Cancelled));
    }
    Ok(())
}

pub fn is_transfer_cancellation(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(<dyn std::error::Error + Send + Sync>::is::<Cancelled>)
}
