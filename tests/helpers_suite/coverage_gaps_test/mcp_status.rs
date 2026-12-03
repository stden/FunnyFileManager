//! Purpose: The MCP status viewer: contents, missing binary and unconfigured IDEs.

use super::*;

// ─── open_mcp_status (handlers.rs lines 606-689) ──────────────────

#[test]
fn test_open_mcp_status_sets_viewer() -> io::Result<()> {
    let temp = TempDir::new()?;
    let mut app = make_app(temp.path())?;

    open_mcp_status(&mut app)?;

    let viewer = app.get_viewer().expect("MCP status viewer opens");
    assert_eq!(viewer.title(), "MCP Server Status");
    assert_eq!(viewer.scroll, ScrollTop::TOP);
    assert_ne!(viewer.lines.len(), 0);

    let all_text = viewer.lines.join("\n");
    assert_status_labels(&all_text);
    assert!(!all_text.contains("Gemini"));
    assert!(!all_text.contains("VS Code/Cursor"));
    assert!(app.status_text().contains("MCP Server"));
    Ok(())
}

fn assert_status_labels(report: &str) {
    for label in [
        "FFM MCP Server",
        "Server:",
        "Supported IDEs:",
        "Claude Code",
        "Claude Desktop",
        "Codex",
        "Grok",
        "Junie",
        "Kiro",
        "Remote HTTP (ChatGPT, Claude.ai, Grok):",
        "ffm-mcp --http",
        "Commands:",
        "Tools:",
        "list_directory",
        "s3_copy",
    ] {
        assert!(report.contains(label), "missing {label}");
    }
}

#[test]
fn test_open_mcp_status_binary_not_found() -> io::Result<()> {
    let temp = TempDir::new()?;
    let mut app = make_app(temp.path())?;

    // Binary won't exist at the temp dir
    open_mcp_status(&mut app)?;

    let all_text = app.get_viewer().unwrap().lines.join("\n");
    // A new `App` looks at no machine, so no server is found anywhere.
    assert!(all_text.contains("ffm-mcp was not found next to ffm or on PATH."));

    Ok(())
}

#[test]
fn test_event_loop_f9_mcp_status() -> io::Result<()> {
    let temp = TempDir::new()?;
    fs::write(temp.path().join("file.txt"), b"data")?;
    let mut app = make_app(temp.path())?;
    app.left_panel.select(Some(0));

    run_events(
        app,
        vec![
            Event::Key(key_event(KeyCode::F(9))),
            Event::Key(key_event(KeyCode::Esc)), // close viewer
            Event::Key(key_event(KeyCode::F(10))),
            // F10 now asks before quitting; Enter answers Yes.
            Event::Key(key_event(KeyCode::Enter)),
        ],
    )
}

// ─── MCP status IDE config branches (handlers.rs lines 659-662) ─────

#[test]
fn test_open_mcp_status_ide_config_not_configured() -> io::Result<()> {
    let temp = TempDir::new()?;

    // Claude Code's project config, without "ffm-mcp": "not configured".
    // The screen reads the active panel's folder, so no working directory
    // has to change for it to be found.
    let mcp_json = temp.path().join(".mcp.json");
    let mut f = File::create(&mcp_json)?;
    write!(f, r#"{{"some_other_tool": true}}"#)?;

    let mut app = make_app(temp.path())?;
    open_mcp_status(&mut app)?;

    let all_text = app.get_viewer().unwrap().lines.join("\n");
    let claude = all_text
        .lines()
        .find(|line| line.trim_start().starts_with("Claude Code"))
        .expect("a Claude Code row");
    assert!(claude.ends_with("⊘ not configured"), "{claude}");

    Ok(())
}
