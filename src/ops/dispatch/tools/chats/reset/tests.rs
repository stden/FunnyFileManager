//! Profile fixtures use an inert runner and a private temporary directory.
use super::*;

#[test]
fn test_clear_gemini_preserves_antigravity_and_unrelated_files() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(".gemini");
    for folder in ["tmp/chats", "antigravity", "unknown"] {
        fs::create_dir_all(root.join(folder)).unwrap();
        fs::write(root.join(folder).join("data"), "original").unwrap();
    }
    fs::write(root.join("oauth_creds.json"), "{}").unwrap();
    clear_gemini(&root).unwrap();
    clear_gemini(&root).unwrap();
    assert!(!root.join("tmp").exists());
    assert!(!root.join("oauth_creds.json").exists());
    for name in ["antigravity/data", "unknown/data"] {
        assert_eq!(fs::read_to_string(root.join(name)).unwrap(), "original");
    }
}

#[test]
fn test_unavailable_logout_preserves_profiles_and_sibling_settings() {
    let temp = tempfile::tempdir().unwrap();
    let host = Host::default();
    let home = temp.path();
    fs::write(home.join(".claude.json"), "keep").unwrap();
    for client in [AiClient::Claude, AiClient::Codex] {
        let root = home.join(client.folder());
        fs::create_dir(&root).unwrap();
        fs::write(root.join("settings"), "keep").unwrap();
        assert!(logout(&host, home, client).is_err());
        assert!(run(&host, home, client).is_err());
        assert_eq!(fs::read_to_string(root.join("settings")).unwrap(), "keep");
    }
    assert_eq!(
        fs::read_to_string(home.join(".claude.json")).unwrap(),
        "keep"
    );
}

#[test]
fn test_reset_refuses_file_or_repository_in_place_of_profile() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(".gemini");
    fs::write(&root, "keep").unwrap();
    assert!(directory(&root).is_err());
    assert!(run(&Host::default(), temp.path(), AiClient::Gemini).is_err());
    assert_eq!(fs::read_to_string(&root).unwrap(), "keep");
    fs::remove_file(&root).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join("settings.json"), "keep").unwrap();
    assert!(run(&Host::default(), temp.path(), AiClient::Gemini).is_err());
    assert_eq!(
        fs::read_to_string(root.join("settings.json")).unwrap(),
        "keep"
    );
}

struct StubRunner(Exit);

impl crate::mcp_clients::Runner for StubRunner {
    fn run(&self, _call: &CliCall) -> io::Result<crate::mcp_clients::Captured> {
        Ok(crate::mcp_clients::Captured {
            exit: self.0,
            stdout: String::new(),
            stderr: String::new(),
        })
    }
}

fn host_with_bin(bin: &Path, exit: Exit) -> Host {
    let suffix = if cfg!(windows) { ".exe" } else { "" };
    for name in ["codex", "claude"] {
        let exe = bin.join(format!("{name}{suffix}"));
        fs::write(&exe, b"").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    Host {
        home: None,
        search_path: vec![bin.to_owned()],
        program_suffixes: vec![suffix.to_owned()],
        runner: std::sync::Arc::new(StubRunner(exit)),
        ..Host::default()
    }
}

#[test]
fn run_rejects_custom_codex_home_and_handles_logout_success_and_failure() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    let bin = home.join("bin");
    fs::create_dir(&bin).unwrap();
    let env = crate::test_support::EnvVarGuard::set("CODEX_HOME", &home.join("other"));
    fs::create_dir(home.join(".codex")).unwrap();
    assert!(run(&Host::default(), home, AiClient::Codex).is_err());
    drop(env);

    let fail_host = host_with_bin(&bin, Exit::Failure(Some(1)));
    assert!(run(&fail_host, home, AiClient::Codex).is_err());
    assert!(home.join(".codex").exists());

    let ok_host = host_with_bin(&bin, Exit::Success);
    assert!(run(&ok_host, home, AiClient::Codex).is_ok());
    assert!(!home.join(".codex").exists());

    fs::create_dir(home.join(".claude")).unwrap();
    fs::write(home.join(".claude.json"), "{}").unwrap();
    assert!(run(&ok_host, home, AiClient::Claude).is_ok());
    assert!(!home.join(".claude").exists());
    assert!(!home.join(".claude.json").exists());
}

#[test]
fn run_clears_claude_profile_with_non_file_or_absent_settings() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    let bin = home.join("bin");
    fs::create_dir(&bin).unwrap();
    let ok_host = host_with_bin(&bin, Exit::Success);

    fs::create_dir(home.join(".claude")).unwrap();
    fs::create_dir(home.join(".claude.json")).unwrap();
    assert!(run(&ok_host, home, AiClient::Claude).is_ok());
    assert!(home.join(".claude.json").is_dir());

    fs::remove_dir(home.join(".claude.json")).unwrap();
    fs::create_dir(home.join(".claude")).unwrap();
    assert!(run(&ok_host, home, AiClient::Claude).is_ok());
}

#[test]
fn run_clears_gemini_without_invoking_external_logout() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    fs::create_dir_all(home.join(".gemini/history")).unwrap();
    fs::write(home.join(".gemini/history/item"), "x").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(home, home.join(".gemini/commands")).unwrap();
    let msg = run(&Host::default(), home, AiClient::Gemini).unwrap();
    assert!(msg.contains("Gemini CLI cache"));
    assert!(!home.join(".gemini/history").exists());
}

#[cfg(windows)]
#[test]
fn gemini_reset_does_not_follow_reparse_points() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("outside");
    let link = temp.path().join("commands");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("keep"), "original").unwrap();
    crate::test_support::make_dir_link(&target, &link).unwrap();
    assert_eq!(
        directory(&link).unwrap_err().to_string(),
        "Skipped a reparse point"
    );
    clear_gemini(temp.path()).unwrap();
    assert_eq!(fs::read_to_string(target.join("keep")).unwrap(), "original");
}
