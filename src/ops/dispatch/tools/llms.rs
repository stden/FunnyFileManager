//! Local inventory. No client is launched and no cloud credentials are read.
use crate::{
    models::App,
    ops::{mcp_install, viewer},
};
use std::{collections::BTreeSet, path::Path};
mod stores;

const CLIENTS: &[(&str, &str, &str)] = &[
    ("Codex", "codex", ".codex"),
    ("Claude Code", "claude", ".claude"),
    ("Antigravity", "antigravity", ".gemini/antigravity"),
    ("Gemini CLI", "gemini", ".gemini"),
    ("Cursor", "cursor", ".cursor"),
    ("OpenCode", "opencode", ".config/opencode"),
    ("Windsurf", "windsurf", ".windsurf"),
    ("Ollama", "ollama", ".ollama"),
    ("LM Studio", "lms", ".lmstudio"),
    ("Jan", "jan", ".jan"),
    ("llama.cpp", "llama-server", ".cache/llama.cpp"),
    ("GPT4All", "gpt4all", "AppData/Local/nomic.ai/GPT4All"),
];

fn processes(app: &App) -> Option<BTreeSet<String>> {
    let host = app.task_host.host()?;
    let sample = host.reader().ok()?.sample().ok()?;
    Some(
        sample
            .processes
            .into_iter()
            .map(|p| {
                let mut name = p.name;
                name.make_ascii_lowercase();
                if name.strip_suffix(".exe").is_some() {
                    name.truncate(name.len().saturating_sub(4));
                }
                name
            })
            .collect(),
    )
}

pub(super) fn report(app: &App) -> Vec<String> {
    let host = &app.live.mcp_host;
    let mut lines = stores::inventory(host);
    let running = processes(app);
    lines.push(String::new());
    lines.push("AI clients | program on PATH | profile folder | running process".to_owned());
    for &(name, exe, profile) in CLIENTS {
        let installed = mcp_install::survey::find_program(host, exe).is_some();
        let profile = host
            .home
            .as_deref()
            .is_some_and(|home| has_profile(home, profile));
        let active = running.as_ref().map_or("unknown", |set| {
            label(set.contains(exe) || set.contains(&name.to_ascii_lowercase()))
        });
        lines.push(format!(
            "{name:<18} {:<12} {:<12} {active}",
            label(installed),
            label(profile)
        ));
    }
    lines.push(String::new());
    lines.push("FFM MCP registrations (configuration does not prove a live session)".to_owned());
    lines.extend(viewer::mcp_client_lines(
        host,
        mcp_install::active_folder(app),
    ));
    lines
}

fn has_profile(home: &Path, relative: &str) -> bool {
    home.join(relative)
        .symlink_metadata()
        .is_ok_and(|m| m.is_dir())
}

const fn label(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "-"
    }
}

#[cfg(test)]
mod tests;
