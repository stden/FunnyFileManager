//! Pure parser and formatter for Windows Event Log XML payloads (`:winmsg`).

use std::io;
use std::str::FromStr;

use jiff::Timestamp;
use roxmltree::{Document, Node};

const EVENT_NS: &str = "http://schemas.microsoft.com/win/2004/08/events/event";

/// Formats one rendered Windows Event XML document and optional message text
/// into a single human-readable diagnostic line.
pub fn format_event_line(xml: &str, message: &str) -> io::Result<String> {
    let doc = Document::parse(xml).map_err(io::Error::other)?;
    let system = system_node(&doc).ok_or_else(|| io::Error::other("missing System node"))?;
    let provider = child_by_name(system, "Provider")
        .and_then(|node| node.attribute("Name"))
        .ok_or_else(|| io::Error::other("missing Provider Name"))?;
    let identifier = child_by_name(system, "EventID")
        .and_then(|node| node.text())
        .unwrap_or("?");
    let level = level_label(
        child_by_name(system, "Level")
            .and_then(|node| node.text())
            .and_then(|raw| raw.parse::<u8>().ok())
            .unwrap_or(0),
    );
    let stamp = child_by_name(system, "TimeCreated")
        .and_then(|node| node.attribute("SystemTime"))
        .ok_or_else(|| io::Error::other("missing TimeCreated SystemTime"))?;
    let formatted_date = format_utc_stamp(stamp)?;
    let compact_msg = message.replace("\r\n", " ").replace('\n', " ");
    let trimmed = compact_msg.trim();
    Ok(if trimmed.is_empty() {
        format!("{formatted_date} [{level}] {provider} ({identifier})")
    } else {
        format!("{formatted_date} [{level}] {provider} ({identifier}) {trimmed}")
    })
}

fn system_node<'a>(doc: &'a Document<'a>) -> Option<Node<'a, 'a>> {
    doc.root_element()
        .children()
        .find(|node| is_event_tag(*node, "System"))
}

fn child_by_name<'a>(parent: Node<'a, 'a>, name: &str) -> Option<Node<'a, 'a>> {
    parent.children().find(|node| is_event_tag(*node, name))
}

fn is_event_tag(node: Node<'_, '_>, name: &str) -> bool {
    node.is_element()
        && node.tag_name().name() == name
        && node.tag_name().namespace().is_none_or(|ns| ns == EVENT_NS)
}

const fn level_label(level: u8) -> &'static str {
    match level {
        1 => "Critical",
        2 => "Error",
        3 => "Warning",
        4 => "Information",
        5 => "Verbose",
        _ => "Unknown",
    }
}

fn format_utc_stamp(raw: &str) -> io::Result<String> {
    let ts = Timestamp::from_str(raw).map_err(io::Error::other)?;
    Ok(ts.strftime("%Y-%m-%d %H:%M:%SZ").to_string())
}

#[cfg(windows)]
pub(super) fn collect_system_messages() -> io::Result<String> {
    let events = crate::platform::query_system_events(20)?;
    let mut lines = Vec::with_capacity(events.len());
    for event in events {
        lines.push(format_event_line(&event.xml, &event.message)?);
    }
    Ok(lines.join("\n"))
}
