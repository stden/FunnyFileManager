//! Offline tests for LLM client and process inventory reporting.
use super::*;
use crate::models::{Panel, Pid};
use crate::test_support::processes::{one_core, process, FixtureHost};
use std::sync::Arc;

#[test]
fn report_lists_processes_profiles_and_installed_binaries() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    let bin = home.join("bin");
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    let suffix = if cfg!(windows) { ".exe" } else { "" };
    let exe = bin.join(format!("codex{suffix}"));
    std::fs::write(&exe, b"").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let panel = Panel::new(home.to_owned()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    app.live.mcp_host.home = Some(home.to_owned());
    app.live.mcp_host.search_path = vec![bin];
    app.live.mcp_host.program_suffixes = vec![suffix.to_owned()];
    let p1 = process(Pid::new(1).unwrap(), "codex.exe");
    let p2 = process(Pid::new(2).unwrap(), "claude");
    app.task_host
        .install(Arc::new(FixtureHost::new(vec![one_core(vec![p1, p2])])));

    let text = report(&app).join("\n");
    assert!(text.contains("Codex"));
    assert!(text.contains("Claude Code"));
}
