//! Resolve Windows Node shims after workspace trust. The dialog only looks at files.

use super::{environment::Environment, launch, recipes, InstallError};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
};

enum Candidate {
    Bundled(PathBuf),
    Shim(PathBuf),
    NodeOnly(PathBuf),
}

fn discover(environment: &dyn Environment) -> Result<Candidate, InstallError> {
    let nodes = environment.runtimes(&["node"]);
    let first = nodes
        .first()
        .ok_or(InstallError::Missing(recipes::NODE_MISSING))?;
    // Prefer a complete installation anywhere on PATH over a version-manager shim.
    for node in &nodes {
        if recipes::npm_cli(node).is_ok() {
            return Ok(Candidate::Bundled(node.clone()));
        }
    }
    if let Some(shim) = nodes
        .iter()
        .find(|node| node.with_file_name("npm.exe").is_file())
    {
        return Ok(Candidate::Shim(shim.clone()));
    }
    Ok(Candidate::NodeOnly(first.clone()))
}

/// Like Java version detection, checking the shim itself is deferred until trust.
pub(super) fn available(environment: &dyn Environment) -> Result<(), InstallError> {
    match discover(environment)? {
        Candidate::Bundled(_) | Candidate::Shim(_) => Ok(()),
        Candidate::NodeOnly(node) => recipes::npm_cli(&node).map(drop),
    }
}

/// Keep the same executable for the npm command, receipt and server launch.
/// A new preparation checks PATH again so changing the active version works.
pub(super) struct Runtime<'a> {
    environment: &'a dyn Environment,
    node: PathBuf,
}

impl<'a> Runtime<'a> {
    pub(super) fn resolve(
        environment: &'a dyn Environment,
        cache: &Path,
        stop: &AtomicBool,
    ) -> Result<Self, InstallError> {
        let node = match discover(environment)? {
            Candidate::Shim(shim) => real_node(environment, &shim, cache, stop)?,
            // An already installed server needs only node, not npm.
            Candidate::Bundled(node) | Candidate::NodeOnly(node) => node,
        };
        Ok(Self { environment, node })
    }
}

fn real_node(
    environment: &dyn Environment,
    shim: &Path,
    cache: &Path,
    stop: &AtomicBool,
) -> Result<PathBuf, InstallError> {
    // Resolve from the private cache, outside the project and any local mise.toml.
    let output = environment.run(
        Command::new(shim)
            .args(["-p", "process.execPath"])
            .current_dir(cache)
            .env_remove("NODE_OPTIONS")
            .env_remove("NODE_PATH"),
        stop,
    )?;
    parse_node(&output, shim)
}

fn parse_node(output: &[u8], shim: &Path) -> Result<PathBuf, InstallError> {
    let invalid = InstallError::Missing("LSP installation requires a working Node.js runtime");
    let text = std::str::from_utf8(output)
        .map_err(|_error| invalid)?
        .trim_end_matches(['\r', '\n']);
    let node = Path::new(text);
    if text.contains(['\r', '\n', '\0'])
        || !node.is_absolute()
        || !node
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|name| name.eq_ignore_ascii_case("node.exe"))
        || node == shim
        || !launch::runnable(node)
    {
        return Err(invalid);
    }
    Ok(node.to_path_buf())
}

impl Environment for Runtime<'_> {
    fn program(&self, names: &[&str], missing: &'static str) -> Result<PathBuf, InstallError> {
        if names == ["node"] {
            Ok(self.node.clone())
        } else {
            self.environment.program(names, missing)
        }
    }

    fn run(&self, command: &mut Command, stop: &AtomicBool) -> Result<Vec<u8>, InstallError> {
        self.environment.run(command, stop)
    }
}
