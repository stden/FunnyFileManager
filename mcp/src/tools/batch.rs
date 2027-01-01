//! Purpose: Copying, moving and deleting many entries in one call, each
//! failure reported beside its entry.

use super::default_true;
use crate::fsops::{self, Moved};
use crate::naming::{entry_name, join_child};
use crate::FfmServer;
use rmcp::{
    handler::server::wrapper::Parameters, model::CallToolResult, tool, tool_router,
    ErrorData as McpError,
};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

mod copy;
mod dry_run;
#[cfg(test)]
mod tests;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BatchParams {
    /// List of source paths
    pub paths: Vec<String>,
    /// Destination directory (for copy/move)
    #[serde(default)]
    pub destination: Option<String>,
    /// Allow recursive directory operations (default: true)
    #[serde(default = "default_true")]
    pub recursive: bool,
    /// Preview entries and errors without writing or deleting on disk (default: false)
    #[serde(default)]
    pub dry_run: bool,
}

#[tool_router(router = batch_tools, vis = "pub(super)")]
impl FfmServer {
    /// Copy multiple files/directories into a destination directory.
    #[tool(
        description = "Copy multiple files/directories into a destination directory. Use dry_run=true to preview without modifying disk."
    )]
    pub(crate) fn batch_copy(
        &self,
        Parameters(params): Parameters<BatchParams>,
    ) -> Result<CallToolResult, McpError> {
        let dest = prepare_batch_dest(self, &params)?;
        if !params.dry_run && params.paths.is_empty() {
            fs::create_dir_all(&dest).map_err(crate::tools::io_error)?;
        }
        Ok(dry_run::transfer_report(
            &dest,
            &params.paths,
            "copied",
            "total_copied",
            params.dry_run,
            |src_path| {
                if params.dry_run {
                    self.preview_transfer_entry(&dest, src_path, Some(params.recursive), false)
                        .map(|name| (name, None))
                } else {
                    copy::copy_batch_entry(self, &dest, src_path, params.recursive)
                        .map(|name| (name, None))
                }
            },
        ))
    }

    /// Move multiple files/directories into a destination directory.
    #[tool(
        description = "Move multiple files/directories into a destination directory. Use dry_run=true to preview without modifying disk."
    )]
    pub(crate) fn batch_move(
        &self,
        Parameters(params): Parameters<BatchParams>,
    ) -> Result<CallToolResult, McpError> {
        let dest = prepare_batch_dest(self, &params)?;
        if !params.dry_run && params.paths.is_empty() {
            fs::create_dir_all(&dest).map_err(crate::tools::io_error)?;
        }
        Ok(dry_run::transfer_report(
            &dest,
            &params.paths,
            "moved",
            "total_moved",
            params.dry_run,
            |src_path| {
                if params.dry_run {
                    return self
                        .preview_transfer_entry(&dest, src_path, None, true)
                        .map(|name| (name, None));
                }
                match move_batch_entry(self, &dest, src_path)? {
                    (name, Moved::Whole) => Ok((name, None)),
                    (name, Moved::Leaving(left)) => Ok((name, Some(left.to_string()))),
                }
            },
        ))
    }

    /// Delete multiple files/directories.
    #[tool(
        description = "Delete multiple files/directories at once. Use dry_run=true to preview without modifying disk."
    )]
    pub(crate) fn batch_delete(
        &self,
        Parameters(params): Parameters<BatchParams>,
    ) -> Result<CallToolResult, McpError> {
        if !params.dry_run {
            self.require_readwrite()?;
        }
        Ok(dry_run::delete_report(
            &params.paths,
            params.dry_run,
            |src_path| {
                let path = self.safe_path_nofollow_entry(src_path)?;
                if path == self.root() {
                    return Err("cannot delete or move root directory".to_owned());
                }
                if params.dry_run {
                    preview_delete_entry(&path, params.recursive)?;
                } else {
                    fsops::remove_entry(&path, params.recursive).map_err(|e| e.to_string())?;
                }
                Ok(path.display().to_string())
            },
        ))
    }

    fn preview_transfer_entry(
        &self,
        dest: &Path,
        src_path: &str,
        recursive: Option<bool>,
        reject_root: bool,
    ) -> Result<String, String> {
        let source = self.safe_path_nofollow_entry(src_path)?;
        if reject_root && source == self.root() {
            return Err("cannot delete or move root directory".to_owned());
        }
        let meta = fs::symlink_metadata(&source).map_err(|e| e.to_string())?;
        if recursive == Some(false) && meta.is_dir() {
            return Err("cannot copy directory without recursive=true".to_owned());
        }
        let name = entry_name(&source);
        let target = join_child(dest, &name)?;
        ensure_not_self_copy(&source, &target)?;
        if fs::symlink_metadata(&target).is_ok() {
            return Err(format!("destination already exists: {}", target.display()));
        }
        Ok(name)
    }
}

fn prepare_batch_dest(server: &FfmServer, params: &BatchParams) -> Result<PathBuf, McpError> {
    let dest = server.safe_path_create(
        params
            .destination
            .as_deref()
            .ok_or_else(|| McpError::invalid_params("destination is required", None))?,
    )?;
    if !params.dry_run {
        server.require_readwrite()?;
    }
    Ok(dest)
}

fn move_batch_entry(
    server: &FfmServer,
    dest: &Path,
    src_path: &str,
) -> Result<(String, Moved), String> {
    let source = server.safe_path_nofollow_entry(src_path)?;
    if source == server.root() {
        return Err("cannot delete or move root directory".to_owned());
    }
    let name = entry_name(&source);
    let target = join_child(dest, &name)?;
    ensure_not_self_copy(&source, &target)?;
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let moved = fsops::move_entry(&source, &target).map_err(|e| e.to_string())?;
    Ok((name, moved))
}

fn preview_delete_entry(path: &Path, recursive: bool) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !recursive && meta.is_dir() && fs::read_dir(path).is_ok_and(|mut it| it.next().is_some()) {
        return Err("cannot delete non-empty directory without recursive=true".to_owned());
    }
    Ok(())
}

fn ensure_not_self_copy(source: &Path, target: &Path) -> Result<(), String> {
    if target.starts_with(source) && fs::symlink_metadata(source).is_ok_and(|m| m.is_dir()) {
        return Err(format!(
            "cannot copy a directory into itself: {}",
            source.display()
        ));
    }
    Ok(())
}
