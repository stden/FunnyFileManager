//! Purpose: Shared std-only sccache scan and checked, single-object removal.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[path = "sccache/guard.rs"]
mod guard;
use guard::{Directory, Identity};

const HEX: &str = "0123456789abcdef";

pub(super) struct Cache {
    root: PathBuf,
    id: Identity,
    pub(super) objects: Vec<Object>,
}

pub(super) struct Object {
    key: String,
    buckets: [(char, Identity); 2],
    id: Identity,
    pub(super) bytes: u64,
    pub(super) last_used: SystemTime,
}

impl Object {
    fn unchanged(&self, root: Identity, meta: &fs::Metadata) -> io::Result<bool> {
        Ok(guard::regular(root, meta)
            && self.id == guard::identity(meta)?
            && self.bytes == meta.len()
            && self.last_used == last_used(meta)?)
    }
}

fn last_used(meta: &fs::Metadata) -> io::Result<SystemTime> {
    Ok(meta.modified()?.max(meta.accessed()?))
}

/// Read only plain objects at a/b/ab… with a full lowercase 64-digit hash.
pub(super) fn scan(root: &Path) -> io::Result<Cache> {
    let dir = Directory::root(root)?;
    let mut objects = Vec::new();
    for a in HEX.chars() {
        let Some(first) = dir.bucket(a)? else {
            continue;
        };
        for b in HEX.chars() {
            if let Some(second) = first.bucket(b)? {
                collect(&second, [(a, first.id), (b, second.id)], &mut objects)?;
            }
        }
    }
    objects.sort_unstable_by_key(|object| object.last_used);
    Ok(Cache {
        root: root.to_owned(),
        id: dir.id,
        objects,
    })
}

fn collect(
    dir: &Directory,
    buckets: [(char, Identity); 2],
    objects: &mut Vec<Object>,
) -> io::Result<()> {
    let [(a, _), (b, _)] = buckets;
    let prefix = format!("{a}{b}");
    for entry in fs::read_dir(&dir.path)? {
        let entry = entry?;
        let Ok(key) = entry.file_name().into_string() else {
            continue;
        };
        if key.len() != 64 || !key.starts_with(&prefix) || !key.bytes().all(hex_digit) {
            continue;
        }
        let Some(meta) = guard::present(entry.metadata())?.filter(|m| guard::regular(dir.id, m))
        else {
            continue;
        };
        objects.push(Object {
            key,
            buckets,
            id: guard::identity(&meta)?,
            bytes: meta.len(),
            last_used: last_used(&meta)?,
        });
    }
    Ok(())
}

fn hex_digit(byte: u8) -> bool {
    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
}

impl Cache {
    /// Skip recent, busy, replaced or refreshed entries. Never remove a directory.
    pub(super) fn remove(&self, object: &Object, cutoff: SystemTime) -> io::Result<u64> {
        if object.last_used >= cutoff {
            return Ok(0);
        }
        match self.remove_old(object) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
            result => result,
        }
    }

    fn remove_old(&self, object: &Object) -> io::Result<u64> {
        let mut directory = Directory::root(&self.root)?;
        if directory.id != self.id {
            return Err(io::Error::other("sccache root changed"));
        }
        for (digit, id) in object.buckets {
            let Some(bucket) = directory.bucket(digit)? else {
                return Ok(0);
            };
            if bucket.id != id {
                return Ok(0);
            }
            directory = bucket;
        }
        let path = directory.path.join(&object.key);
        if !object.unchanged(self.id, &fs::symlink_metadata(&path)?)? {
            return Ok(0);
        }
        let handle = guard::open(&path)?;
        if handle.try_lock().is_err()
            || !object.unchanged(self.id, &handle.metadata()?)?
            || !object.unchanged(self.id, &fs::symlink_metadata(&path)?)?
        {
            return Ok(0);
        }
        fs::remove_file(path)?;
        Ok(object.bytes)
    }
}
