//! Purpose: Exercise Cargo cache boundaries with real locks and temporary files.
use super::prune;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}
const OBJECT: &str = "debug/build/demo/0123456789abcdef/out/libdemo-0123456789abcdef.rlib";
const SESSION: &str =
    "release/incremental/demo-0oomyc6toqqol/s-hp2b921vrj-1g41yps-e2edcise8n8pi1nak8pt7w7od";
fn old(path: &Path) -> io::Result<()> {
    fs::write(path, b"abcd")?;
    let time = SystemTime::now() - Duration::from_secs(10_000);
    File::open(path)?.set_times(fs::FileTimes::new().set_modified(time).set_accessed(time))
}
fn fixture() -> io::Result<Fixture> {
    let path = std::env::temp_dir().canonicalize()?.join(format!(
        "ffm-cargo-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path)?;
    let dir = Fixture(path);
    let p = &dir.0;
    fs::write(
        p.join(".rustc_info.json"),
        br#"{"rustc_fingerprint":42,"outputs":{}}"#,
    )?;
    fs::create_dir_all(p.join(OBJECT).parent().unwrap())?;
    fs::create_dir_all(p.join(SESSION))?;
    fs::create_dir_all(p.join("debug/build/demo/0123456789abcdef/fingerprint"))?;
    for name in ["debug/.cargo-lock", "release/.cargo-lock"] {
        File::create(p.join(name))?;
    }
    old(&p.join(OBJECT))?;
    Ok(dir)
}
fn cutoff() -> SystemTime {
    SystemTime::now() - Duration::from_secs(3_600)
}
#[test]
fn preview_budget_busy_and_protected_files() -> io::Result<()> {
    let dir = fixture()?;
    let p = &dir.0;
    let binary = p.join("debug/app");
    old(&binary)?;
    let recent = p.join(OBJECT).with_extension("rmeta");
    fs::write(&recent, b"new")?;
    assert_eq!(prune(p, cutoff(), 7, true)?, (7, 0));
    assert_eq!(prune(p, cutoff(), 3, false)?, (7, 4));
    let lock = File::open(p.join("debug/.cargo-lock"))?;
    lock.lock()?;
    assert_eq!(prune(p, cutoff(), 0, true)?.1, 0);
    assert!(p.join(OBJECT).exists());
    // Unlock explicitly: a child another test is spawning can still hold a
    // copy of this descriptor, and closing ours would leave the lock taken.
    lock.unlock()?;
    assert_eq!(prune(p, cutoff(), 0, true)?.1, 4);
    assert!(!p.join(OBJECT).exists());
    assert!(binary.exists() && recent.exists());
    Ok(())
}
#[test]
fn only_closed_old_incremental_sessions() -> io::Result<()> {
    let dir = fixture()?;
    let p = &dir.0;
    let session = p.join(SESSION);
    old(&session.join("dep-graph.bin"))?;
    old(&session.join("query-cache.bin"))?;
    let unexpected = session.join("unrelated");
    old(&unexpected)?;
    assert_eq!(prune(p, cutoff(), 0, true)?.1, 4);
    assert!(unexpected.exists());
    fs::remove_file(unexpected)?;
    assert_eq!(prune(p, cutoff(), 0, true)?.1, 8);
    assert!(!session.exists());
    Ok(())
}
#[test]
fn rejects_fake_roots_and_links() -> io::Result<()> {
    let dir = fixture()?;
    let p = &dir.0;
    let alias = p.join("alias");
    symlink(p, &alias)?;
    assert!(prune(&alias, cutoff(), 0, true).is_err());
    fs::remove_file(p.join(".rustc_info.json"))?;
    assert!(prune(p, cutoff(), 0, true).is_err());
    fs::write(p.join("CACHEDIR.TAG"),"Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n")?;
    fs::hard_link(p.join(OBJECT), p.join("important"))?;
    symlink(p.join(OBJECT), p.join(OBJECT).with_extension("rmeta"))?;
    assert_eq!(prune(p, cutoff(), 0, true)?.1, 0);
    assert!(p.join(OBJECT).exists());
    Ok(())
}

#[test]
fn reject_objects_changed_or_moved_after_preview() -> io::Result<()> {
    let dir = fixture()?;
    let path = dir.0.join(OBJECT);
    let root = super::Root::validate(&dir.0)?;
    let items = super::scan::profile(&root, &dir.0.join("debug"))?;
    let item = &items[0];
    fs::write(&path, "recompiled")?;
    assert_eq!(item.remove(&root)?, 0);
    assert_eq!(fs::read(&path)?, b"recompiled");
    fs::remove_file(&path)?;
    assert_eq!(item.remove(&root)?, 0);
    fs::remove_dir(&item.directory)?;
    assert_eq!(item.remove(&root)?, 0);
    Ok(())
}

#[test]
fn keep_newest_and_ignore_unrecognized_cache_files() -> io::Result<()> {
    let dir = fixture()?;
    let object = dir.0.join(OBJECT);
    let meta = object.with_extension("rmeta");
    old(&meta)?;
    let t = SystemTime::now() - Duration::from_secs(8_000);
    File::open(&meta)?.set_times(fs::FileTimes::new().set_modified(t).set_accessed(t))?;
    old(&object.with_file_name("data.rlib"))?;
    fs::create_dir_all(dir.0.join("debug/build/demo/local/out"))?;
    fs::create_dir_all(dir.0.join("debug/incremental/unrelated"))?;
    fs::create_dir_all(dir.0.join(SESSION).with_file_name("s-working"))?;
    assert_eq!(prune(&dir.0, cutoff(), 4, true)?, (8, 4));
    assert!(!object.exists());
    assert!(meta.is_file());
    assert!(object.with_file_name("data.rlib").exists());
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn reject_foreign_cargo_cache_owner() {
    assert!(super::check_owner(0, 1000).is_err());
}

#[test]
fn stray_files_and_linked_session_data_survive_pruning() -> io::Result<()> {
    let dir = fixture()?;
    let stray = dir.0.join("debug/build/README");
    let other = dir.0.join(OBJECT).with_extension("so");
    old(&stray)?;
    old(&other)?;
    let link = dir.0.join(SESSION).join("dep-graph.bin");
    symlink(&other, &link)?;
    assert_eq!(prune(&dir.0, cutoff(), 0, true)?, (4, 4));
    assert!(stray.is_file() && other.is_file() && link.is_symlink());
    Ok(())
}

#[test]
fn scan_recognizes_o_and_dwo_incremental_objects() -> io::Result<()> {
    let dir = fixture()?;
    let session = dir.0.join(SESSION);
    let obj = session.join("a1b2c3d4e5f6g7h8i9j0k1l2m.o");
    let dwo = session.join("a1b2c3d4e5f6g7h8i9j0k1l2m.dwo");
    old(&session.join("dep-graph.bin"))?;
    old(&obj)?;
    old(&dwo)?;
    let (seen, _) = prune(&dir.0, cutoff(), 0, false)?;
    assert_eq!(seen, 16);
    Ok(())
}

#[test]
fn allows_group_writable_but_rejects_world_writable_cargo_cache() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let dir = fixture()?;
    let debug = dir.0.join("debug");
    fs::set_permissions(&debug, fs::Permissions::from_mode(0o775))?;
    assert_eq!(prune(&dir.0, cutoff(), 0, false)?, (4, 4));
    fs::set_permissions(&debug, fs::Permissions::from_mode(0o777))?;
    assert_eq!(prune(&dir.0, cutoff(), 0, false)?, (0, 0));
    Ok(())
}
