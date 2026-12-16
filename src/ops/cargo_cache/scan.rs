//! Purpose: Recognize only hashed Cargo libraries and completed incremental sessions.
use super::{Candidate, Root};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn dirs(root: &Root, path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    if root.directory(path) {
        for entry in fs::read_dir(path)? {
            let dir = entry?.path();
            if root.directory(&dir) {
                paths.push(dir);
            }
        }
    }
    Ok(paths)
}

fn hex(name: &str) -> bool {
    name.len() == 16 && name.bytes().all(|b| b.is_ascii_hexdigit())
}

fn library(name: &str, expected: Option<&str>) -> bool {
    let Some((stem, "rlib" | "rmeta")) = name.rsplit_once('.') else {
        return false;
    };
    let Some((base, hash)) = stem.rsplit_once('-') else {
        return false;
    };
    base.starts_with("lib") && hex(hash) && expected.is_none_or(|key| key == hash)
}

fn libraries(
    root: &Root,
    dir: &Path,
    key: Option<&str>,
    items: &mut Vec<Candidate>,
) -> io::Result<()> {
    if !root.directory(dir) {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if !name.to_str().is_some_and(|s| library(s, key)) {
            continue;
        }
        if let Some(meta) = root.file(&entry.path()) {
            items.push(Candidate {
                directory: dir.to_owned(),
                files: vec![(name.into(), meta)],
                session: false,
            });
        }
    }
    Ok(())
}

fn identifier(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

fn complete_session(name: &str) -> bool {
    let mut parts = name.split('-');
    matches!((parts.next(),parts.next(),parts.next(),parts.next(),parts.next()),
        (Some("s"),Some(a),Some(b),Some(c),None) if identifier(a,10)&&identifier(b,7)&&identifier(c,25))
}

fn incremental(name: &str) -> bool {
    matches!(
        name,
        "dep-graph.bin" | "query-cache.bin" | "work-products.bin" | "metadata.rmeta"
    ) || matches!(name.rsplit_once('.'),Some((key,"o"|"dwo")) if identifier(key,25))
}

fn session(root: &Root, dir: &Path) -> io::Result<Option<Candidate>> {
    if !dir
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(complete_session)
    {
        return Ok(None);
    }
    let mut files = Vec::new();
    let mut graph = false;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if !name.to_str().is_some_and(incremental) {
            return Ok(None);
        }
        let Some(meta) = root.file(&entry.path()) else {
            return Ok(None);
        };
        graph |= name == "dep-graph.bin";
        files.push((name.into(), meta));
    }
    Ok(graph.then(|| Candidate {
        directory: dir.to_owned(),
        files,
        session: true,
    }))
}

pub(super) fn profile(root: &Root, path: &Path) -> io::Result<Vec<Candidate>> {
    let mut items = Vec::new();
    libraries(root, &path.join("deps"), None, &mut items)?;
    for package in dirs(root, &path.join("build"))? {
        for build in dirs(root, &package)? {
            let hash = build
                .file_name()
                .and_then(|s| s.to_str())
                .filter(|s| hex(s));
            if hash.is_some() && root.directory(&build.join("fingerprint")) {
                libraries(root, &build.join("out"), hash, &mut items)?;
            }
        }
    }
    for krate in dirs(root, &path.join("incremental"))? {
        if !krate
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.rsplit_once('-'))
            .is_some_and(|(_, key)| identifier(key, 13))
        {
            continue;
        }
        for dir in dirs(root, &krate)? {
            if let Some(item) = session(root, &dir)? {
                items.push(item);
            }
        }
    }
    Ok(items)
}
