//! Purpose: Initialize stderr logging in human-readable or single-line JSON format.

use std::fmt;
use std::io;
use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::fmt::format::{FormatEvent, FormatFields, Writer};
use tracing_subscriber::fmt::FmtContext;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::EnvFilter;

#[cfg(test)]
mod tests;

/// Output format for the MCP server's `stderr` diagnostic logs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LogFormat {
    #[default]
    Human,
    Json,
}

impl LogFormat {
    /// Select logging format from `FFM_MCP_LOG_JSON` (`1` selects JSON; anything else human).
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_env_value(std::env::var("FFM_MCP_LOG_JSON").ok().as_deref())
    }

    /// Parse an optional `FFM_MCP_LOG_JSON` value into [`LogFormat`].
    #[must_use]
    pub fn from_env_value(raw: Option<&str>) -> Self {
        match raw {
            Some("1") => Self::Json,
            _ => Self::Human,
        }
    }
}

/// Single-line JSON `FormatEvent` formatter for `--log-json` / `FFM_MCP_LOG_JSON=1`.
#[derive(Debug, Clone, Copy, Default)]
pub struct JsonLineFormat;

struct RawDebug<'a>(&'a dyn fmt::Debug);

impl fmt::Display for RawDebug<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

struct JsonVisitor<'a>(&'a mut serde_json::Map<String, serde_json::Value>);

impl Visit for JsonVisitor<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.0.insert(
            field.name().to_owned(),
            serde_json::Value::String(format!("{}", RawDebug(value))),
        );
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(
            field.name().to_owned(),
            serde_json::Value::String(value.to_owned()),
        );
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.0
            .insert(field.name().to_owned(), serde_json::Value::from(value));
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.0
            .insert(field.name().to_owned(), serde_json::Value::from(value));
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.0
            .insert(field.name().to_owned(), serde_json::Value::from(value));
    }
}

impl<S, N> FormatEvent<S, N> for JsonLineFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        _ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let mut fields = serde_json::Map::new();
        event.record(&mut JsonVisitor(&mut fields));
        let meta = event.metadata();
        let line = serde_json::json!({
            "level": meta.level().as_str(),
            "target": meta.target(),
            "fields": fields,
        });
        writeln!(writer, "{line}")
    }
}

/// Initialize global `tracing` subscriber writing to `stderr` (never `stdout`).
pub fn init_logging(format: LogFormat) {
    let filter = EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into());
    match format {
        LogFormat::Json => {
            drop(
                tracing_subscriber::fmt()
                    .with_env_filter(filter)
                    .with_writer(io::stderr)
                    .with_ansi(false)
                    .event_format(JsonLineFormat)
                    .try_init(),
            );
        }
        LogFormat::Human => {
            drop(
                tracing_subscriber::fmt()
                    .with_env_filter(filter)
                    .with_writer(io::stderr)
                    .with_ansi(false)
                    .try_init(),
            );
        }
    }
}
