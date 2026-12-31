//! Purpose: `Given` steps that lay out a scenario on disk: the temp root,
//! files and subdirectories in it, symlinks, out-of-root targets and modes.

use crate::world::McpWorld;
use cucumber::given;
use std::fs;
use tempfile::TempDir;

#[given("a temporary directory")]
async fn given_temp_dir(w: &mut McpWorld) {
    w.temp_dir = Some(TempDir::new().expect("create temp dir"));
}

#[given(expr = "a file {string} with content {string}")]
async fn given_file(w: &mut McpWorld, name: String, content: String) {
    let path = w.temp_path().join(&name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    let unescaped = content.replace("\\n", "\n");
    fs::write(&path, &unescaped).unwrap_or_else(|e| panic!("write {}: {}", path.display(), e));
}

#[given(expr = "a subdirectory {string}")]
async fn given_subdir(w: &mut McpWorld, name: String) {
    let path = w.temp_path().join(&name);
    fs::create_dir_all(&path).unwrap_or_else(|e| panic!("mkdir {}: {}", path.display(), e));
}

#[given(expr = "a symlink {string} pointing to {string}")]
async fn given_symlink(w: &mut McpWorld, link: String, target: String) {
    let link_path = w.temp_path().join(&link);
    let target_path = w.temp_path().join(&target);
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target_path, &link_path)
        .unwrap_or_else(|e| panic!("symlink {}: {}", link_path.display(), e));
    #[cfg(windows)]
    {
        let result = if target_path.is_dir() {
            std::os::windows::fs::symlink_dir(&target_path, &link_path)
        } else {
            std::os::windows::fs::symlink_file(&target_path, &link_path)
        };
        result.unwrap_or_else(|e| panic!("symlink {}: {}", link_path.display(), e));
    }
}

#[given(expr = "a file {string} with content {string} outside the root")]
async fn given_outside_file(w: &mut McpWorld, name: String, content: String) {
    let path = w.outside_path().join(&name);
    fs::write(&path, content.replace("\\n", "\n"))
        .unwrap_or_else(|e| panic!("write {}: {}", path.display(), e));
}

/// A link *inside* the root naming a file outside it — what a caller plants
/// when the confinement stops at the directory a walk starts from.
#[given(expr = "a symlink {string} pointing outside the root at {string}")]
async fn given_outside_symlink(w: &mut McpWorld, link: String, target: String) {
    let link_path = w.temp_path().join(&link);
    let target_path = w.outside_path().join(&target);
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target_path, &link_path)
        .unwrap_or_else(|e| panic!("symlink {}: {}", link_path.display(), e));
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(&target_path, &link_path)
        .unwrap_or_else(|e| panic!("symlink {}: {}", link_path.display(), e));
}

#[given(expr = "the file {string} has mode {string}")]
async fn given_mode(w: &mut McpWorld, name: String, mode: String) {
    let path = w.temp_path().join(&name);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let bits = u32::from_str_radix(&mode, 8).expect("octal mode");
        fs::set_permissions(&path, fs::Permissions::from_mode(bits))
            .unwrap_or_else(|e| panic!("chmod {}: {}", path.display(), e));
    }
    #[cfg(not(unix))]
    drop((path, mode));
}

#[given(expr = "a hard link {string} to {string}")]
async fn given_hard_link(w: &mut McpWorld, link: String, target: String) {
    let link_path = w.temp_path().join(&link);
    let target_path = w.temp_path().join(&target);
    fs::hard_link(&target_path, &link_path)
        .unwrap_or_else(|e| panic!("hard_link {}: {}", link_path.display(), e));
}

#[given(expr = "a named pipe {string}")]
async fn given_named_pipe(w: &mut McpWorld, name: String) {
    let path = w.temp_path().join(&name);
    #[cfg(unix)]
    {
        let status = std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap_or_else(|e| panic!("mkfifo {}: {}", path.display(), e));
        assert!(status.success(), "mkfifo failed for {}", path.display());
    }
    #[cfg(not(unix))]
    unreachable!(
        "@unix scenario skipped on non-Unix for {name}: {}",
        path.display()
    );
}

#[given(expr = "a file {string} starting with {string} and {int} copies of {string}")]
async fn given_repeated_file(
    w: &mut McpWorld,
    name: String,
    prefix: String,
    count: usize,
    chunk: String,
) {
    let path = w.temp_path().join(&name);
    let body = format!("{prefix}{}", chunk.repeat(count));
    fs::write(&path, body).unwrap_or_else(|e| panic!("write {}: {}", path.display(), e));
}
