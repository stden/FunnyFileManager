//! Purpose: Validate sccache directories and files without following links.
use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const TAG: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55\n#\n\
    # This file is a cache directory tag created by sccache.\n";

#[cfg(unix)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Identity {
    device: u64,
    inode: u64,
    owner: u32,
}

#[cfg(unix)]
pub(super) fn identity(meta: &Metadata) -> io::Result<Identity> {
    use std::os::unix::fs::MetadataExt;
    if meta.nlink() == 0 {
        return Err(io::Error::other("sccache entry disappeared"));
    }
    Ok(Identity {
        device: meta.dev(),
        inode: meta.ino(),
        owner: meta.uid(),
    })
}

#[cfg(not(unix))]
pub(super) type Identity = std::time::SystemTime;

#[cfg(not(unix))]
pub(super) fn identity(meta: &Metadata) -> io::Result<Identity> {
    meta.created()
}

#[cfg(windows)]
fn linked(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn linked(meta: &Metadata) -> bool {
    meta.is_symlink()
}

#[cfg(unix)]
fn belongs_to(root: Identity, meta: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.uid() == root.owner && meta.dev() == root.device && (meta.is_dir() || meta.nlink() == 1)
}

#[cfg(not(unix))]
fn belongs_to(_root: Identity, _meta: &Metadata) -> bool {
    true
}

/// A cache eviction can race either directory lookup or object inspection.
pub(super) fn present(result: io::Result<Metadata>) -> io::Result<Option<Metadata>> {
    match result {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn regular(root: Identity, meta: &Metadata) -> bool {
    meta.is_file() && !linked(meta) && belongs_to(root, meta)
}

pub(super) fn open(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Linux x86-64 O_NOFOLLOW | O_NONBLOCK. The standalone utility uses std only.
        options.custom_flags(0o400_000 | 0o4_000);
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Linux aarch64 O_NOFOLLOW | O_NONBLOCK.
        options.custom_flags(0o100_000 | 0o4_000);
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // macOS O_NOFOLLOW | O_NONBLOCK.
        options.custom_flags(0x0100 | 0x0004);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(OPEN_REPARSE_POINT);
    }
    options.open(path)
}

pub(super) struct Directory {
    pub(super) path: PathBuf,
    pub(super) id: Identity,
    #[cfg(target_os = "linux")]
    _handle: File,
}

impl Directory {
    fn new(path: &Path, meta: &Metadata) -> io::Result<Self> {
        let id = identity(meta)?;
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd;
            // Keep each bucket pinned across listing, lock acquisition and unlink.
            let handle = open(path)?;
            if identity(&handle.metadata()?)? != id {
                return Err(io::Error::other("sccache directory has changed"));
            }
            Ok(Self {
                path: PathBuf::from(format!("/proc/self/fd/{}", handle.as_raw_fd())),
                id,
                _handle: handle,
            })
        }
        #[cfg(not(target_os = "linux"))]
        Ok(Self {
            path: path.to_owned(),
            id,
        })
    }

    pub(super) fn root(path: &Path) -> io::Result<Self> {
        let meta = fs::symlink_metadata(path)?;
        if !path.is_absolute() || path.parent().is_none() || !meta.is_dir() || linked(&meta) {
            return Err(io::Error::other("Invalid sccache directory"));
        }
        #[cfg(target_os = "linux")]
        if meta_owner(&meta) != meta_owner(&fs::metadata("/proc/self")?)
            || path.canonicalize()? != path
        {
            return Err(io::Error::other("Untrusted sccache directory"));
        }
        let dir = Self::new(path, &meta)?;
        let tag = dir.path.join("CACHEDIR.TAG");
        if !regular(dir.id, &fs::symlink_metadata(&tag)?) || !valid_tag(&tag, dir.id)? {
            return Err(io::Error::other("Missing sccache signature"));
        }
        Ok(dir)
    }

    pub(super) fn bucket(&self, digit: char) -> io::Result<Option<Self>> {
        let path = self.path.join(digit.to_string());
        present(fs::symlink_metadata(&path))?
            .filter(|m| m.is_dir() && !linked(m) && belongs_to(self.id, m))
            .map(|m| Self::new(&path, &m))
            .transpose()
    }
}

#[cfg(target_os = "linux")]
fn meta_owner(meta: &Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt;
    meta.uid()
}

fn valid_tag(path: &Path, root: Identity) -> io::Result<bool> {
    let mut file = open(path)?;
    let mut bytes = [0; TAG.len()];
    Ok(regular(root, &file.metadata()?) && file.read_exact(&mut bytes).is_ok() && bytes == TAG)
}

#[cfg(test)]
#[path = "guard/tests.rs"]
mod tests;
