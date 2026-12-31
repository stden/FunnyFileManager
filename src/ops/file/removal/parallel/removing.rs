//! Purpose: The two steps that take names away: a batch of files from one
//! folder, and the emptied folders of one depth.

use std::io;
use std::path::{Path, PathBuf};

#[cfg(any(test, tarpaulin))]
use super::super::test_support::Window;
#[cfg(all(unix, any(test, tarpaulin)))]
use super::super::RemovalStep;
#[cfg(unix)]
use super::Tree;
use super::{Coordinator, EntryItem, LinkKind};
use crate::utils::FailedAt;

impl Coordinator {
    pub(super) fn unlink_files(&self, files: Vec<EntryItem>) -> io::Result<()> {
        // A batch comes from one listing, so all of it sits in one folder.
        let parent = files.first().and_then(|(path, _)| path.parent());
        let parent = parent.map_or_else(PathBuf::new, Path::to_path_buf);
        if self.is_stopped() {
            return Ok(());
        }
        #[cfg(any(test, tarpaulin))]
        super::super::test_support::before(self.hook.as_ref(), Window::Unlink, Some(&parent));
        let unlink = self.unlinker(&parent);
        let unlink = unlink.map_err(FailedAt::for_path(&parent))?;
        let mut count = 0_u64;
        let mut last = None;
        for (path, link) in files.into_iter().take_while(|_| !self.is_stopped()) {
            unlink(&path, link).map_err(FailedAt::for_path(&path))?;
            count += 1;
            last = Some(path);
        }
        self.note_removed(count, last);
        Ok(())
    }

    pub(super) fn note_removed(&self, count: u64, last: Option<PathBuf>) {
        let mut queue = self.lock();
        queue.removed = queue.removed.saturating_add(count);
        if last.is_some() {
            queue.current = last;
        }
        drop(queue);
        self.main_cv.notify_one();
    }

    /// Unlinks names of `parent` through one handle of that folder.
    #[cfg(unix)]
    fn unlinker(
        &self,
        parent: &Path,
    ) -> io::Result<impl Fn(&Path, LinkKind) -> io::Result<()> + '_> {
        let folder = self.tree.folder(parent)?;
        Ok(move |path: &Path, _: LinkKind| {
            #[cfg(any(test, tarpaulin))]
            super::super::forced_with(self.forced, RemovalStep::RemoveFile)?;
            Tree::unlink(&folder, path)
        })
    }

    #[cfg(not(unix))]
    #[expect(clippy::unnecessary_wraps, reason = "the Unix one opens a handle")]
    #[cfg_attr(
        not(any(test, tarpaulin)),
        expect(clippy::unused_self, reason = "the Unix one uses the root handle")
    )]
    fn unlinker(
        &self,
        _parent: &Path,
    ) -> io::Result<impl Fn(&Path, LinkKind) -> io::Result<()> + '_> {
        Ok(move |path: &Path, link: LinkKind| {
            super::super::remove_link_or_file_with(
                path,
                link,
                #[cfg(any(test, tarpaulin))]
                self.forced,
            )
        })
    }

    pub(super) fn remove_dirs(&self, dirs: Vec<PathBuf>) -> io::Result<()> {
        for path in dirs.into_iter().take_while(|_| !self.is_stopped()) {
            #[cfg(any(test, tarpaulin))]
            super::super::test_support::before(
                self.hook.as_ref(),
                Window::RemoveDir,
                path.parent(),
            );
            self.remove_folder(&path)
                .map_err(FailedAt::for_path(&path))?;
        }
        Ok(())
    }

    #[cfg(unix)]
    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        #[cfg(any(test, tarpaulin))]
        super::super::forced_with(self.forced, RemovalStep::RemoveDir)?;
        self.tree.remove_dir(path)
    }

    #[cfg(not(unix))]
    #[cfg_attr(
        not(any(test, tarpaulin)),
        expect(clippy::unused_self, reason = "the Unix one uses the root handle")
    )]
    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        super::super::remove_empty_dir(
            path,
            #[cfg(any(test, tarpaulin))]
            self.forced,
        )
    }
}
