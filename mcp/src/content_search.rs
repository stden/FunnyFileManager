//! Root-confined content search and its bounded result scan.

mod pattern;

use super::{json_response, walkable_type, FfmServer, GrepParams};
use crate::walk::{Gaps, WALK_BUDGET};
pub use pattern::PreparedPattern;
use rmcp::{model::CallToolResult, ErrorData as McpError};
use serde_json::json;
use std::io;
use std::{fs, path::Path};

#[cfg(test)]
mod tests;

/// Matches one answer may carry, whatever the caller asks for.
const MAX_MATCHES: usize = 1_000;
/// Characters of one matching line that are returned.
const MAX_LINE_CHARS: usize = 2_000;

struct GrepRun {
    results: Vec<serde_json::Value>,
    max: usize,
    visited: usize,
    /// Entries to visit before giving up.
    budget: usize,
    gaps: Gaps,
    line: String,
    lower: String,
}

impl GrepRun {
    fn new(max: usize) -> Self {
        Self {
            results: Vec::new(),
            max: max.min(MAX_MATCHES),
            visited: 0,
            budget: WALK_BUDGET,
            gaps: Gaps::default(),
            line: String::new(),
            lower: String::new(),
        }
    }
}

pub fn grep(server: &FfmServer, params: &GrepParams) -> Result<CallToolResult, McpError> {
    let path = server.safe_path(&params.path)?;
    if !path.is_dir() {
        return Err(McpError::invalid_params(
            format!("not a directory: {}", path.display()),
            None,
        ));
    }
    let prepared = PreparedPattern::new(&params.pattern.to_lowercase());
    let mut run = GrepRun::new(params.max_results);

    grep_recursive(&path, &prepared, params.extension.as_deref(), &mut run);

    let mut result = json!({
        "pattern": params.pattern,
        "root": path.display().to_string(),
        "count": run.results.len(),
        "matches": run.results,
    });
    run.gaps.report(&mut result);
    Ok(json_response(&result))
}

fn grep_recursive(
    dir: &Path,
    pattern: &PreparedPattern,
    ext_filter: Option<&str>,
    run: &mut GrepRun,
) {
    for entry in run.gaps.listed(fs::read_dir(dir)) {
        if run.gaps.truncated {
            return;
        }
        if run.visited >= run.budget {
            run.gaps.truncated = true;
            return;
        }
        run.visited += 1;
        let Some(file_type) = walkable_type(&entry) else {
            continue;
        };
        if file_type.is_dir() {
            grep_recursive(&entry.path(), pattern, ext_filter, run);
        } else if searchable_entry(&entry, file_type, ext_filter) {
            grep_file(&entry.path(), pattern, run);
        }
    }
}

/// Append matches from one file, stopping at the first match past the limit.
fn grep_file(path: &Path, pattern: &PreparedPattern, run: &mut GrepRun) {
    use std::io::BufRead;

    let Ok(file) = fs::File::open(path) else {
        return run.gaps.skip();
    };
    let mut reader = io::BufReader::new(file);
    let mut line_num = 0usize;
    let mut display_path: Option<String> = None;
    loop {
        run.line.clear();
        match reader.read_line(&mut run.line) {
            Ok(0) => return,
            Ok(_) => {}
            Err(error) => return run.gaps.unread(&error),
        }
        line_num += 1;
        if pattern.matches(&run.line, &mut run.lower) {
            if run.results.len() >= run.max {
                run.gaps.truncated = true;
                return;
            }
            let file_label = display_path.get_or_insert_with(|| path.display().to_string());
            run.results
                .push(found(file_label, line_num, run.line.trim()));
        }
    }
}

fn found(file: &str, line: usize, content: &str) -> serde_json::Value {
    let cut = content.char_indices().nth(MAX_LINE_CHARS);
    if let Some(shown) = cut.and_then(|(end, _)| content.get(..end)) {
        json!({
            "file": file,
            "line": line,
            "content": shown,
            "content_truncated": true,
        })
    } else {
        json!({
            "file": file,
            "line": line,
            "content": content,
        })
    }
}

#[cfg(test)]
pub fn contains_lowercased(haystack: &str, needle_lower: &str) -> bool {
    PreparedPattern::new(needle_lower).matches(haystack, &mut String::new())
}

#[expect(
    clippy::filetype_is_file,
    reason = "skip FIFOs, sockets and device nodes"
)]
fn searchable_entry(
    entry: &fs::DirEntry,
    file_type: fs::FileType,
    extension: Option<&str>,
) -> bool {
    if let Some(ext) = extension {
        let name = entry.file_name();
        let matches_ext = Path::new(&name)
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value.eq_ignore_ascii_case(ext));
        if !matches_ext {
            return false;
        }
    }
    file_type.is_file() && entry.metadata().map_or(0, |meta| meta.len()) <= 10 * 1024 * 1024
}
