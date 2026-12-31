//! CLI transcript inventory uses only file metadata. Reset requires a separate confirmation.
use crate::{
    mcp_clients::Host,
    models::{AiClient, App, FileSize, Overlay, Viewer},
    status::Status,
};
use std::{
    io,
    path::{Path, PathBuf},
    time::SystemTime,
};
mod reset;
#[cfg(test)]
mod tests;

struct Chat {
    path: PathBuf,
    size: u64,
    modified: SystemTime,
}

fn home(host: &Host) -> io::Result<&Path> {
    host.home
        .as_deref()
        .filter(|p| p.is_absolute() && p.parent().is_some())
        .ok_or_else(|| io::Error::other("Local user profile unavailable"))
}

pub(super) fn open(app: &mut App) -> io::Result<()> {
    let base = home(&app.live.mcp_host)?;
    let mut lines = vec![
        "Client           Archive chats >24h     Sign out + erase profile".to_owned(),
        "Codex                   F5                      1".to_owned(),
        "Gemini CLI              F6                      2".to_owned(),
        "Claude Code             F7                      3".to_owned(),
        "Close the client before reset. Local settings, history and plugins will be lost."
            .to_owned(),
        "Only default CLI profiles. Cloud data, shared sign-ins and project files stay.".to_owned(),
    ];
    for client in [AiClient::Codex, AiClient::Gemini, AiClient::Claude] {
        match list(base, client) {
            Ok(chats) => describe(&mut lines, client, chats),
            Err(error) => lines.push(format!("{}: {error}", client.name())),
        }
    }
    let mut viewer = Viewer::report("Local AI sessions", lines);
    viewer.chat_controls = true;
    app.set_overlay(Overlay::Viewer(viewer));
    Ok(())
}

fn describe(lines: &mut Vec<String>, client: AiClient, mut chats: Vec<Chat>) {
    chats.sort_unstable_by_key(|chat| std::cmp::Reverse(chat.modified));
    let bytes = chats.iter().fold(0u64, |sum, c| sum.saturating_add(c.size));
    lines.push(format!(
        "{} | {} sessions | {}",
        client.name(),
        chats.len(),
        FileSize::from_bytes(bytes)
    ));
    for chat in chats {
        let date = jiff::Timestamp::try_from(chat.modified).map_or_else(
            |_err| String::from("?"),
            |stamp| stamp.strftime("%F %R UTC").to_string(),
        );
        let name = chat.path.file_name().unwrap_or_default().to_string_lossy();
        lines.push(format!(
            "  {date}  {}  {}",
            FileSize::from_bytes(chat.size),
            crate::ui::printable_name(&name)
        ));
    }
}

fn list(base: &Path, client: AiClient) -> io::Result<Vec<Chat>> {
    let root = base.join(client.folder());
    if !root.try_exists()? {
        return Ok(Vec::new());
    }
    reset::directory(&root)?;
    let folders: &[&str] = match client {
        AiClient::Codex => &["sessions", "archived_sessions"],
        AiClient::Gemini => &["tmp"],
        AiClient::Claude => &["projects"],
    };
    let mut chats = Vec::new();
    let mut budget = 20000usize;
    for folder in folders {
        let path = root.join(folder);
        if path.try_exists()? {
            scan(client, &path, 0, &mut budget, &mut chats)?;
        }
    }
    Ok(chats)
}

fn scan(
    client: AiClient,
    dir: &Path,
    depth: u8,
    budget: &mut usize,
    chats: &mut Vec<Chat>,
) -> io::Result<()> {
    reset::directory(dir)?;
    for item in dir.read_dir()? {
        *budget = budget
            .checked_sub(1)
            .ok_or_else(|| io::Error::other("Too many session entries"))?;
        let path = item?.path();
        let meta = path.symlink_metadata()?;
        if meta.is_dir() && depth < 5 {
            scan(client, &path, depth + 1, budget, chats)?;
        } else if meta.is_file() && transcript(client, &path, depth) {
            chats.push(Chat {
                path,
                size: meta.len(),
                modified: meta.modified()?,
            });
        }
    }
    Ok(())
}

fn transcript(client: AiClient, path: &Path, depth: u8) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let jsonl = path.extension().is_some_and(|ext| ext == "jsonl");
    match client {
        AiClient::Codex => jsonl && name.starts_with("rollout-"),
        AiClient::Claude => jsonl && depth == 1,
        AiClient::Gemini => {
            path.parent().is_some_and(|p| p.ends_with("chats"))
                && name.starts_with("session-")
                && (jsonl || path.extension().is_some_and(|ext| ext == "json"))
        }
    }
}

fn archive(base: &Path, client: AiClient) -> io::Result<String> {
    let mut count = 0;
    for chat in list(base, client)? {
        if !chat
            .modified
            .elapsed()
            .is_ok_and(|age| age.as_secs() > 86400)
        {
            continue;
        }
        let mut dest = chat.path.as_os_str().to_owned();
        dest.push(".ffm-archived");
        if !Path::new(&dest).try_exists()? {
            std::fs::rename(chat.path, dest)?;
            count += 1;
        }
    }
    Ok(format!(
        "Archived {count} transcripts. Remove .ffm-archived to restore."
    ))
}

pub(in crate::ops) fn confirm(app: &mut App, client: AiClient, erase: bool) {
    let host = &app.live.mcp_host;
    let result = home(host).and_then(|base| {
        if erase {
            reset::run(host, base, client)
        } else {
            archive(base, client)
        }
    });
    match result {
        Ok(message) => app.set_status(Status::CommandOutput(message)),
        Err(error) => app.set_status(Status::Error(error.to_string())),
    }
}
