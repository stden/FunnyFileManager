//! Limit account cleanup to known default CLI locations. Never remove a custom root.
use crate::{
    mcp_clients::{CliCall, Exit, Host},
    models::AiClient,
    ops::mcp_install::survey::find_program,
};
use std::{fs, io, path::Path, time::Duration};

#[cfg(test)]
mod tests;

pub(super) fn directory(path: &Path) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("Skipped a reparse point"));
        }
    }
    if !meta.is_dir() {
        return Err(io::Error::other("Expected a regular directory"));
    }
    Ok(())
}

fn validate(root: &Path, client: AiClient) -> io::Result<()> {
    let var = match client {
        AiClient::Codex => "CODEX_HOME",
        AiClient::Claude => "CLAUDE_CONFIG_DIR",
        AiClient::Gemini => "GEMINI_CLI_HOME",
    };
    if std::env::var_os(var).is_some_and(|v| Path::new(&v) != root) {
        return Err(io::Error::other(
            "Custom CLI profile detected. Reset cancelled.",
        ));
    }
    directory(root)?;
    if root.join(".git").try_exists()? {
        return Err(io::Error::other(
            "Profile is a Git repository. Reset cancelled.",
        ));
    }
    Ok(())
}
fn logout(host: &Host, home: &Path, client: AiClient) -> io::Result<()> {
    let (binary, args) = match client {
        AiClient::Codex => ("codex", vec!["logout".to_owned()]),
        AiClient::Claude => ("claude", vec!["auth".to_owned(), "logout".to_owned()]),
        AiClient::Gemini => return Ok(()),
    };
    let program = find_program(host, binary)
        .ok_or_else(|| io::Error::other("CLI unavailable for sign-out"))?;
    let result = host.runner.run(&CliCall {
        program,
        args,
        cwd: home.to_owned(),
        timeout: Duration::from_secs(12),
    })?;
    if result.exit != Exit::Success {
        return Err(io::Error::other("Sign-out failed. Profile retained."));
    }
    Ok(())
}

pub(super) fn run(host: &Host, home: &Path, client: AiClient) -> io::Result<String> {
    let root = home.join(client.folder());
    validate(&root, client)?;
    logout(host, home, client)?;
    directory(&root)?;
    if client == AiClient::Gemini {
        clear_gemini(&root)?;
        return Ok(
            "Gemini CLI cache and local login cleared. External Google credentials are unchanged."
                .to_owned(),
        );
    }
    fs::remove_dir_all(&root)?;
    if client == AiClient::Claude {
        let settings = home.join(".claude.json");
        if settings.try_exists()? && settings.symlink_metadata()?.is_file() {
            fs::remove_file(settings)?;
        }
    }
    Ok(format!(
        "{} signed out and local profile removed",
        client.name()
    ))
}

const GEMINI: &[&str] = &[
    "oauth_creds.json",
    "google_accounts.json",
    "settings.json",
    "state.json",
    "installation_id",
    "projects.json",
    "history",
    "tmp",
    "extensions",
    "trustedFolders.json",
    "GEMINI.md",
    "commands",
    "policies",
    "skills",
    "agents",
    "mcp-oauth-tokens.json",
];
/// Gemini shares its parent with Antigravity. Only remove the CLI's own data.
fn clear_gemini(root: &Path) -> io::Result<()> {
    for name in GEMINI {
        let path = root.join(name);
        if !path.try_exists()? {
            continue;
        }
        let meta = path.symlink_metadata()?;
        if meta.is_file() {
            fs::remove_file(path)?;
        } else if meta.is_dir() {
            directory(&path)?;
            fs::remove_dir_all(path)?;
        }
    }
    Ok(())
}
