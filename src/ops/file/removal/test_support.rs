//! Purpose: A test-only seam between listing a folder and working inside it,
//! where another process could swap the folder for a link.

use std::{cell::RefCell, path::Path, sync::Arc};

/// Which step is about to work inside a folder.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Window {
    List,
    Unlink,
    RemoveDir,
}

pub type Hook = Arc<dyn Fn(Window, &Path) + Send + Sync>;

thread_local! {
    pub static BEFORE_FOLDER: RefCell<Option<Hook>> = const { RefCell::new(None) };
}

/// Tell the installed hook that `folder` is about to be worked in.
pub fn before(hook: Option<&Hook>, window: Window, folder: Option<&Path>) {
    if let (Some(hook), Some(folder)) = (hook, folder) {
        hook(window, folder);
    }
}
