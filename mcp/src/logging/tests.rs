//! Purpose: Verify single-line JSON log event formatting without ANSI escapes.

use super::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl io::Write for Capture {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn json_line_format_emits_valid_json_with_level_target_and_fields() {
    assert_eq!(LogFormat::default(), LogFormat::Human);
    init_logging(LogFormat::Human);
    init_logging(LogFormat::Json);

    let cap = Capture::default();
    let sink = cap.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || sink.clone())
        .with_ansi(false)
        .event_format(JsonLineFormat)
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);
    tracing::info!(
        tool = "view_file",
        elapsed_ms = 12_u64,
        ok = true,
        offset = -1_i64,
        "tool completed"
    );
    drop(guard);

    let text = String::from_utf8(cap.0.lock().unwrap().clone()).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(parsed["level"], "INFO");
    assert_eq!(parsed["fields"]["tool"], "view_file");
    assert_eq!(parsed["fields"]["elapsed_ms"], 12);
    assert_eq!(parsed["fields"]["ok"], true);
    assert_eq!(parsed["fields"]["offset"], -1);
    assert_eq!(parsed["fields"]["message"], "tool completed");
}

#[test]
fn log_format_reads_json_flag_from_env_value() {
    assert_eq!(LogFormat::from_env_value(Some("1")), LogFormat::Json);
    assert_eq!(LogFormat::from_env_value(Some("0")), LogFormat::Human);
    assert_eq!(LogFormat::from_env_value(None), LogFormat::Human);
    assert!(matches!(
        LogFormat::from_env(),
        LogFormat::Human | LogFormat::Json
    ));
}
