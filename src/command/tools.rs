//! Commands whose arguments must never enter durable history or an external shell.
use super::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tool {
    Models,
    Chats,
    Debug,
    SearchConsole,
    Linear,
    Markdown(String),
    Pdf(String),
    Torrents,
    Add(String),
    Pause(usize),
    Resume(usize),
    Audit(String),
    Events {
        channel: &'static str,
        filter: &'static str,
        limit: usize,
    },
}

pub(super) fn parse(verb: &str, input: &str) -> Command {
    let args = input.trim().strip_prefix(verb).unwrap_or_default().trim();
    let (tool, usage) = match verb {
        "debug" => (args.is_empty().then_some(Tool::Debug), "debug"),
        "gsc" | "search-console" => (args.is_empty().then_some(Tool::SearchConsole), "gsc"),
        "linear" => (args.is_empty().then_some(Tool::Linear), "linear"),
        "chats" => (args.is_empty().then_some(Tool::Chats), "chats"),
        "md" => (Some(Tool::Markdown(args.to_owned())), "md [file]"),
        "pdf" => (Some(Tool::Pdf(args.to_owned())), "pdf [file]"),
        "llms" => (args.is_empty().then_some(Tool::Models), "llms"),
        "seo" => (
            Some(Tool::Audit(
                if args.is_empty() { "site.seo" } else { args }.to_owned(),
            )),
            "seo [file.seo]",
        ),
        "winevents" => (
            events(args),
            "winevents [system|application|setup|security] [errors|warnings|all] [1..500]",
        ),
        _ => (
            torrent(args),
            "torrent [add <file.torrent|magnet:...> | pause <id> | resume <id>]",
        ),
    };
    tool.map_or_else(|| Command::invalid(input, usage), Command::Tool)
}

fn torrent(args: &str) -> Option<Tool> {
    if matches!(args, "" | "list") {
        return Some(Tool::Torrents);
    }
    let (action, value) = args.split_once(char::is_whitespace)?;
    let value = value.trim();
    match action {
        "add" if !value.is_empty() => Some(Tool::Add(value.to_owned())),
        "pause" => Some(Tool::Pause(value.parse().ok()?)),
        "resume" => Some(Tool::Resume(value.parse().ok()?)),
        _ => None,
    }
}

fn events(args: &str) -> Option<Tool> {
    let lower = args.to_ascii_lowercase();
    let mut args = lower.split_whitespace();
    let channel = match args.next().unwrap_or("system") {
        "system" => "System",
        "application" => "Application",
        "setup" => "Setup",
        "security" => "Security",
        _ => return None,
    };
    let filter = match args.next().unwrap_or("warnings") {
        "errors" => "*[System[(Level=1 or Level=2)]]",
        "warnings" => "*[System[(Level=1 or Level=2 or Level=3)]]",
        "all" => "*",
        _ => return None,
    };
    let limit = args.next().unwrap_or("50").parse().ok()?;
    (args.next().is_none() && (1..=500).contains(&limit)).then_some(Tool::Events {
        channel,
        filter,
        limit,
    })
}

impl Tool {
    pub(crate) const fn label(&self) -> &'static str {
        match self {
            Self::Models => "LLMs",
            Self::Chats => "AI sessions",
            Self::Debug => "Diagnostics",
            Self::SearchConsole => "Google Search Console",
            Self::Linear => "Linear",
            Self::Events { .. } => "Event log",
            Self::Audit(_) => "SEO audit",
            Self::Markdown(_) => "Markdown",
            Self::Pdf(_) => "PDF",
            Self::Torrents => "Torrents",
            Self::Add(_) => "Torrent add",
            Self::Pause(_) => "Torrent pause",
            Self::Resume(_) => "Torrent resume",
        }
    }
}

#[cfg(test)]
mod tests;
