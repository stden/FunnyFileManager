//! Purpose: Keep unsafe code inside the reviewed platform and FFI boundaries.
//!
//! The root crate denies `unsafe_code`, so each unsafe item there opts in with
//! an item-level `#[allow(unsafe_code)]`; colorer-sys *is* the FFI crate and
//! allows it throughout; the MCP server forbids it. Every unsafe site must sit
//! in a file on [`BOUNDARIES`], and no boundary may live in state, rendering,
//! key handling or parsing ([`FORBIDDEN_LAYERS`]).

use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

#[path = "unsafe_boundary_test/boundaries.rs"]
mod boundaries;
#[path = "unsafe_boundary_test/finder.rs"]
mod finder;
#[path = "unsafe_boundary_test/fixtures.rs"]
mod fixtures;
use boundaries::BOUNDARIES;
use finder::{scan, sites_in, Site};

/// State, rendering, key handling and parsing: never a place for unsafe code.
const FORBIDDEN_LAYERS: &[&str] = &[
    "src/models",
    "src/ui",
    "src/action",
    "src/popup",
    "src/command",
];

/// Source trees scanned, relative to the repository root.
const ROOTS: &[&str] = &["src", "mcp/src", "colorer-sys/src"];

/// Whether `path` is `layer.rs` or lies under `layer/`.
fn in_forbidden_layer(path: &str) -> bool {
    FORBIDDEN_LAYERS.iter().any(|layer| {
        path.strip_prefix(layer)
            .is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))
    })
}

fn is_boundary(path: &str) -> bool {
    BOUNDARIES.iter().any(|(boundary, _)| *boundary == path)
}

/// One message per site `path` may not hold; empty when it may hold them all.
fn violations(path: &str, sites: &[Site]) -> Vec<String> {
    let reason = if in_forbidden_layer(path) {
        "unsafe is forbidden in this layer"
    } else if is_boundary(path) {
        return Vec::new();
    } else {
        "not a reviewed unsafe boundary"
    };
    sites
        .iter()
        .map(|site| format!("{path}:{}: {} — {reason}", site.line, site.what))
        .collect()
}

#[test]
fn unsafe_code_stays_inside_the_reviewed_boundaries() {
    let offenders: Vec<String> = scan(ROOTS)
        .iter()
        .flat_map(|(path, sites)| violations(path, sites))
        .collect();
    assert_eq!(
        offenders.len(),
        0,
        "unsafe code outside the reviewed boundaries — use a safe API or \
         src/platform, or review the file into BOUNDARIES:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn the_mcp_server_has_no_unsafe_code() {
    let sites: Vec<String> = scan(&["mcp/src"])
        .iter()
        .flat_map(|(path, sites)| {
            sites
                .iter()
                .map(move |site| format!("{path}:{}", site.line))
        })
        .collect();
    assert_eq!(sites.len(), 0, "the MCP server forbids unsafe: {sites:?}");
}

#[test]
fn every_boundary_still_holds_unsafe_code() {
    let scanned = scan(ROOTS);
    let stale: Vec<&str> = BOUNDARIES
        .iter()
        .map(|(boundary, _)| *boundary)
        .filter(|boundary| {
            !scanned
                .iter()
                .any(|(path, sites)| path == boundary && !sites.is_empty())
        })
        .collect();
    assert_eq!(stale.len(), 0, "delete these from BOUNDARIES: {stale:?}");
}

#[test]
fn no_boundary_is_in_a_forbidden_layer_or_the_mcp_server() {
    for (boundary, reason) in BOUNDARIES {
        assert!(!in_forbidden_layer(boundary), "{boundary}: {reason}");
        assert!(!boundary.starts_with("mcp/"), "{boundary}: {reason}");
    }
}
