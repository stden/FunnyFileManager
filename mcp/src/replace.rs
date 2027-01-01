//! Filtered text replacement with dry-run and per-file outcome reporting.

use super::{fsops, globmatch, json_response, walkable_type, FfmServer, ReplaceParams};
use crate::walk::{Gaps, WALK_BUDGET};
use globmatch::CompiledGlob;
use rmcp::{model::CallToolResult, ErrorData as McpError};
use std::{fs, path::Path};

mod report;
#[cfg(test)]
mod tests;
mod text;
use report::{record_error, record_replacement, replacement_report};

pub fn replace(server: &FfmServer, params: &ReplaceParams) -> Result<CallToolResult, McpError> {
    let root = server.safe_path(&params.path)?;
    let compiled_name = validate_replace(&root, params)?;
    let opts = ReplaceOpts {
        find: &params.find,
        replace_with: &params.replace,
        ext_filter: params.extension.as_deref(),
        name_pattern: compiled_name.as_ref(),
        dry_run: params.dry_run,
    };
    let mut run = ReplaceRun::default();
    replace_recursive(&root, &opts, &mut run);
    Ok(replacement_report(&root, params, &run))
}

fn validate_replace<'a>(
    root: &Path,
    params: &'a ReplaceParams,
) -> Result<Option<CompiledGlob<'a>>, McpError> {
    if !root.is_dir() {
        return Err(McpError::invalid_params(
            format!("not a directory: {}", root.display()),
            None,
        ));
    }
    if params.find.is_empty() {
        return Err(McpError::invalid_params(
            "find pattern must not be empty",
            None,
        ));
    }
    params
        .name_pattern
        .as_deref()
        .map(CompiledGlob::compile)
        .transpose()
        .map(|glob| {
            let sensitive = params.case_sensitive;
            glob.map(|g| g.with_case_sensitive(sensitive.unwrap_or(globmatch::HOST_CASE_SENSITIVE)))
        })
        .map_err(|e| McpError::invalid_params(e, None))
}

struct ReplaceOpts<'a> {
    find: &'a str,
    replace_with: &'a str,
    ext_filter: Option<&'a str>,
    name_pattern: Option<&'a CompiledGlob<'a>>,
    dry_run: bool,
}

const MAX_FILE_BYTES_USIZE: usize = 10 * 1024 * 1024;

struct ReplaceRun {
    changed: Vec<serde_json::Value>,
    errors: Vec<serde_json::Value>,
    total: usize,
    visited: usize,
    /// Entries to visit before giving up.
    budget: usize,
    gaps: Gaps,
}

impl Default for ReplaceRun {
    fn default() -> Self {
        Self {
            changed: Vec::new(),
            errors: Vec::new(),
            total: 0,
            visited: 0,
            budget: WALK_BUDGET,
            gaps: Gaps::default(),
        }
    }
}

fn replace_recursive(dir: &Path, opts: &ReplaceOpts<'_>, run: &mut ReplaceRun) {
    for entry in run.gaps.listed(fs::read_dir(dir)) {
        if run.visited >= run.budget {
            run.gaps.truncated = true;
            return;
        }
        run.visited += 1;
        // A link is never opened: `read_to_string` would follow it out of the root.
        let Some(ft) = walkable_type(&entry) else {
            continue;
        };
        #[expect(
            clippy::filetype_is_file,
            reason = "skip FIFOs, sockets and device nodes"
        )]
        let is_file = ft.is_file();
        dispatch_entry(&entry, ft.is_dir(), is_file, opts, run);
    }
}

fn dispatch_entry(
    entry: &fs::DirEntry,
    is_dir: bool,
    is_file: bool,
    opts: &ReplaceOpts<'_>,
    run: &mut ReplaceRun,
) {
    if is_dir {
        replace_recursive(&entry.path(), opts, run);
    } else if is_file {
        replace_file(entry, opts, run);
    }
}

/// Replace one readable text file, recording success only after a completed write.
fn replace_file(entry: &fs::DirEntry, opts: &ReplaceOpts<'_>, run: &mut ReplaceRun) {
    let raw_name = entry.file_name();
    let name = raw_name.to_string_lossy();
    if !text::matches_file(&name, opts)
        || entry.metadata().map_or(0, |m| m.len()) > 10 * 1024 * 1024
    {
        return;
    }
    let path = entry.path();
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) => return run.gaps.unread(&error),
    };
    let Some(first) = content.find(opts.find) else {
        return;
    };
    apply_replacement(&path, &content, first, opts, run);
}

fn apply_replacement(
    path: &Path,
    content: &str,
    first: usize,
    opts: &ReplaceOpts<'_>,
    run: &mut ReplaceRun,
) {
    let rest = content.get(first + opts.find.len()..).unwrap_or_default();
    let count = 1 + rest.matches(opts.find).count();
    let projected = content
        .len()
        .saturating_sub(count.saturating_mul(opts.find.len()))
        .saturating_add(count.saturating_mul(opts.replace_with.len()));
    if projected > MAX_FILE_BYTES_USIZE {
        let msg = "replacement output exceeds maximum file size (10 MiB)";
        return record_error(path, msg, run);
    }
    if opts.dry_run {
        return record_replacement(path, count, run);
    }
    let replaced = text::build_replaced(content, first, projected, opts.find, opts.replace_with);
    match fsops::write_replaced(path, replaced) {
        Ok(()) => record_replacement(path, count, run),
        Err(e) => record_error(path, &e.to_string(), run),
    }
}
