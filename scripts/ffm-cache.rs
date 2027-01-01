//! Purpose: Preview or apply age- and size-limited Rust cache cleanup on Unix.
#[path = "../src/ops/cargo_cache.rs"]
mod cargo_cache;
#[path = "../src/ops/sccache.rs"]
mod sccache;

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

const USAGE: &str =
    "ffm-cache [--apply] [--if-present] (target|sccache|hermes-ci) /absolute/directory KEEP_MiB MIN_HOURS";

struct Limits {
    cutoff: SystemTime,
    keep: u64,
    apply: bool,
}

impl Limits {
    fn sccache(&self, path: &Path) -> io::Result<(u64, u64)> {
        let cache = sccache::scan(path)?;
        let size = cache.objects.iter().map(|o| o.bytes).sum::<u64>();
        let mut removed = 0;
        for object in &cache.objects {
            if object.last_used >= self.cutoff || size.saturating_sub(removed) <= self.keep {
                break;
            }
            removed += if self.apply {
                cache.remove(object, self.cutoff)?
            } else {
                object.bytes
            };
        }
        Ok((size, removed))
    }

    fn target(&self, path: &Path) -> io::Result<(u64, u64)> {
        cargo_cache::prune(path, self.cutoff, self.keep, self.apply)
    }

    fn ci(&self, path: &Path) -> io::Result<(u64, u64)> {
        let mut totals = (0, 0);
        let mut failures = 0;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let name = entry.file_name();
            if !entry.file_type()?.is_dir()
                || name.len() != 64
                || !name.as_encoded_bytes().iter().all(u8::is_ascii_hexdigit)
            {
                continue;
            }
            let target = entry.path().join(".git/hermes-ci-cache/target");
            if !target.try_exists()? {
                continue;
            }
            match self.target(&target) {
                Ok((size, removed)) => {
                    totals.0 += size;
                    totals.1 += removed;
                }
                Err(error) => {
                    failures += 1;
                    eprintln!("Skipping CI cache: {error}");
                }
            }
        }
        if failures > 0 {
            return Err(io::Error::other(format!(
                "{failures} CI caches unavailable, {} bytes processed",
                totals.1
            )));
        }
        Ok(totals)
    }
}

fn number(s: &str, scale: u64) -> io::Result<u64> {
    s.parse::<u64>()
        .ok()
        .and_then(|v| v.checked_mul(scale))
        .ok_or_else(|| io::Error::other(USAGE))
}

fn run(args: &[String], now: SystemTime) -> io::Result<()> {
    let (apply, args) = match args {
        [first, rest @ ..] if first == "--apply" => (true, rest),
        _ => (false, args),
    };
    let (optional, args) = match args {
        [first, rest @ ..] if first == "--if-present" => (true, rest),
        _ => (false, args),
    };
    let [kind, root, keep, hours] = args else {
        return Err(io::Error::other(USAGE));
    };
    let path = Path::new(root);
    let age = number(hours, 3600)?;
    if age < 3600
        || !path.is_absolute()
        || path.parent().is_none()
        || !matches!(kind.as_str(), "target" | "sccache" | "hermes-ci")
    {
        return Err(io::Error::other(USAGE));
    }
    let limits = Limits {
        keep: number(keep, 1 << 20)?,
        cutoff: now
            .checked_sub(Duration::from_secs(age))
            .ok_or_else(|| io::Error::other(USAGE))?,
        apply,
    };
    if optional && !path.try_exists()? {
        println!("{kind} {root} absent");
        return Ok(());
    }
    if path.canonicalize()? != path {
        return Err(io::Error::other(USAGE));
    }
    let (bytes, changed) = match kind.as_str() {
        "target" => limits.target(path)?,
        "sccache" => limits.sccache(path)?,
        "hermes-ci" => limits.ci(path)?,
        _ => return Err(io::Error::other(USAGE)),
    };
    let action = if apply { "unlinked" } else { "would_unlink" };
    println!("{kind} {root} eligible_bytes={bytes} {action}_bytes={changed}");
    Ok(())
}

fn main() -> io::Result<()> {
    run(&env::args().skip(1).collect::<Vec<_>>(), SystemTime::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_and_unsafe_limits() {
        for args in [
            "target / 12 1",
            "target . 0 0",
            "target /tmp 1024 0",
            "sccache /tmp -1 4",
            "--apply target /tmp 18446744073709551615 1",
            "--apply all /tmp 0 1",
        ] {
            let args = args
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>();
            assert!(run(&args, SystemTime::now()).is_err());
        }
    }
    #[test]
    fn scheduled_run_skips_absent_cache_only_when_requested() {
        let missing = std::env::temp_dir().join(format!("absent-ffm-cache-{}", std::process::id()));
        let args = [
            "--if-present".into(),
            "target".into(),
            missing.display().to_string(),
            "0".into(),
            "1".into(),
        ];
        assert!(run(&args[1..], SystemTime::now()).is_err());
        assert!(run(&args, SystemTime::now()).is_ok());
    }
}
