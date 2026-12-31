//! Purpose: Comparing two directories by name and size, and two files byte
//! for byte.

use super::json_response;
use crate::walk::{walk_files_with_gaps, Gaps, WALK_BUDGET};
use crate::FfmServer;
use rmcp::{
    handler::server::wrapper::Parameters, model::CallToolResult, tool, tool_router,
    ErrorData as McpError,
};
use serde::Deserialize;
use serde_json::json;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
#[cfg(test)]
use stream::PairDigests;
use stream::{compare_streams, ComparisonOutcome};

mod stream;
#[cfg(test)]
mod tests;

pub(super) struct FilePairComparison {
    left_size: u64,
    right_size: u64,
    outcome: ComparisonOutcome,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CompareFilesParams {
    /// Absolute path to the first file
    pub left: String,
    /// Absolute path to the second file
    pub right: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CompareParams {
    /// Absolute path to the first directory
    pub left: String,
    /// Absolute path to the second directory
    pub right: String,
}

#[tool_router(router = comparing_tools, vis = "pub(super)")]
impl FfmServer {
    /// What two directories disagree about.
    #[tool(
        description = "Compare two directories: which files are only on the left, only on the right, and which exist in both but differ in size. Compares names and sizes across the trees, not content."
    )]
    pub(crate) fn compare_directories(
        &self,
        Parameters(params): Parameters<CompareParams>,
    ) -> Result<CallToolResult, McpError> {
        let left_root = self.safe_dir(&params.left)?;
        let right_root = self.safe_dir(&params.right)?;

        let result = compare_trees(&left_root, &right_root);
        Ok(json_response(&result))
    }

    /// Whether two files are the same, and where they first stop being so.
    #[tool(
        description = "Compare two files byte for byte. Reports whether they are identical, their sizes and SHA-256 sums, and the offset of the first difference. Different sizes are answered without hashing."
    )]
    pub(crate) fn compare_files(
        &self,
        Parameters(params): Parameters<CompareFilesParams>,
    ) -> Result<CallToolResult, McpError> {
        let left = self.safe_file(&params.left)?;
        let right = self.safe_file(&params.right)?;

        // A size difference settles "identical" without hashing — but not
        // where the difference is. "short" and "much longer content" disagree
        // at byte 0, so the offset is read from the bytes, never guessed from
        // the sizes. Equal-size files fold SHA-256 into the same single read.
        let comparison = compare_file_pair(&left, &right).map_err(crate::tools::io_error)?;

        let mut result = json!({
            "left": left.display().to_string(),
            "right": right.display().to_string(),
            "left_size": comparison.left_size,
            "right_size": comparison.right_size,
            "identical": matches!(comparison.outcome, ComparisonOutcome::Identical(_)),
        });
        record_outcome(&mut result, comparison.outcome);
        Ok(json_response(&result))
    }
}

/// The report of what two trees disagree about.
fn compare_trees(left_root: &Path, right_root: &Path) -> serde_json::Value {
    let (left, mut gaps) = directory_sizes(left_root, WALK_BUDGET);
    let (right, right_gaps) = directory_sizes(right_root, WALK_BUDGET);
    gaps.merge(right_gaps);
    let (only_left, only_right, differing) = diff_trees(&left, &right);

    let mut result = json!({
        "left": left_root.display().to_string(),
        "right": right_root.display().to_string(),
        // What was not seen cannot be called identical.
        "identical": gaps.complete()
            && only_left.is_empty()
            && only_right.is_empty()
            && differing.is_empty(),
        "only_in_left": only_left,
        "only_in_right": only_right,
        "differing_size": differing,
    });
    gaps.report(&mut result);
    result
}

fn compare_file_pair(left: &Path, right: &Path) -> io::Result<FilePairComparison> {
    let left_file = fs::File::open(left)?;
    let right_file = fs::File::open(right)?;
    let left_size = left_file.metadata()?.len();
    let right_size = right_file.metadata()?.len();
    let outcome = compare_streams(left_file, right_file, left_size, right_size)?;
    Ok(FilePairComparison {
        left_size,
        right_size,
        outcome,
    })
}

fn record_outcome(result: &mut serde_json::Value, outcome: ComparisonOutcome) {
    match outcome {
        ComparisonOutcome::Identical(sha256) => {
            result["sha256"] = json!(sha256);
        }
        ComparisonOutcome::Different { offset, digests } => {
            result["first_difference_at"] = json!(offset);
            if let Some(digests) = digests {
                result["left_sha256"] = json!(digests.left_sha256);
                result["right_sha256"] = json!(digests.right_sha256);
            }
        }
    }
}

fn directory_sizes(root: &Path, budget: usize) -> (BTreeMap<String, u64>, Gaps) {
    let mut sizes = BTreeMap::new();
    let gaps = walk_files_with_gaps(root, root, budget, &mut |file| {
        sizes.insert(file.relative, file.size);
    });
    (sizes, gaps)
}

fn diff_trees<'a>(
    left: &'a BTreeMap<String, u64>,
    right: &'a BTreeMap<String, u64>,
) -> (Vec<&'a str>, Vec<&'a str>, Vec<serde_json::Value>) {
    let (mut only_left, mut only_right, mut differing) = (Vec::new(), Vec::new(), Vec::new());
    let (mut li, mut ri) = (left.iter().peekable(), right.iter().peekable());
    while let (Some(&(lk, lv)), Some(&(rk, rv))) = (li.peek(), ri.peek()) {
        match lk.cmp(rk) {
            Ordering::Less => {
                only_left.push(lk.as_str());
                li.next();
            }
            Ordering::Greater => {
                only_right.push(rk.as_str());
                ri.next();
            }
            Ordering::Equal => {
                if lv != rv {
                    differing.push(json!({ "path": lk, "left_size": lv, "right_size": rv }));
                }
                li.next();
                ri.next();
            }
        }
    }
    only_left.extend(li.map(|(k, _)| k.as_str()));
    only_right.extend(ri.map(|(k, _)| k.as_str()));
    (only_left, only_right, differing)
}
