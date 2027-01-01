//! Exercise JSON installation with PATH shims without executing any programs.

use super::{environment::Environment, storage, InstallError, NotInstalled, Probe};
use crate::config::{LspSettings, ServerSettings};
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
};

struct Machine {
    home: tempfile::TempDir,
    shim: PathBuf,
    node: PathBuf,
    response: Result<Vec<u8>, InstallError>,
    probes: Cell<usize>,
    installs: Cell<usize>,
    direct_on_path: bool,
}

impl Machine {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let shim = home.path().join("shims/node.exe");
        let node = home.path().join("Node Program/26/node.exe");
        for path in [&shim, &node] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "fixture").unwrap();
        }
        fs::write(shim.with_file_name("npm.exe"), "shim").unwrap();
        let cli = node.with_file_name("node_modules/npm/bin/npm-cli.js");
        fs::create_dir_all(cli.parent().unwrap()).unwrap();
        fs::write(cli, "npm").unwrap();
        Self {
            home,
            shim,
            response: Ok(format!("{}\r\n", node.display()).into_bytes()),
            node,
            probes: Cell::new(0),
            installs: Cell::new(0),
            direct_on_path: false,
        }
    }

    fn cache(&self) -> PathBuf {
        self.home.path().join("cache")
    }

    fn prepare(&self) -> Result<ServerSettings, InstallError> {
        storage::prepare_with(
            &json(),
            &self.cache(),
            &self.home.path().join("workspace"),
            &AtomicBool::new(false),
            self,
        )
    }
}

fn json() -> ServerSettings {
    LspSettings::catalog().0["json"].clone()
}

impl Environment for Machine {
    fn program(&self, names: &[&str], missing: &'static str) -> Result<PathBuf, InstallError> {
        self.runtimes(names)
            .into_iter()
            .next()
            .ok_or(InstallError::Missing(missing))
    }

    fn runtimes(&self, names: &[&str]) -> Vec<PathBuf> {
        assert_eq!(names, ["node"]);
        let mut paths = vec![self.shim.clone()];
        if self.direct_on_path {
            paths.push(self.node.clone());
        }
        paths
    }

    fn run(&self, command: &mut Command, _: &AtomicBool) -> Result<Vec<u8>, InstallError> {
        let root = command.get_current_dir().unwrap();
        if command.get_program() == self.shim {
            assert_eq!(root, self.cache());
            assert!(command.get_args().eq(["-p", "process.execPath"]));
            self.probes.set(self.probes.get() + 1);
            return self.response.clone();
        }
        assert_eq!(command.get_program(), self.node);
        let cli = self.node.with_file_name("node_modules/npm/bin/npm-cli.js");
        assert_eq!(command.get_args().next(), Some(cli.as_os_str()));
        assert!(command.get_args().any(|arg| arg == "--ignore-scripts"));
        self.installs.set(self.installs.get() + 1);
        let package = root.join("node_modules/vscode-langservers-extracted");
        fs::create_dir_all(&package)?;
        fs::write(
            package.join("package.json"),
            br#"{"bin":{"vscode-json-language-server":"json.js"}}"#,
        )?;
        fs::write(package.join("json.js"), "server")?;
        Ok(Vec::new())
    }
}

#[test]
fn shim_only_path_is_available_before_trust_and_resolves_real_node_after_trust() {
    let machine = Machine::new();
    let path = std::env::join_paths([machine.shim.parent().unwrap()]).unwrap();
    let probe = Probe::new(Some(machine.cache()), Some(path));
    assert_eq!(
        super::availability("json", &json(), machine.home.path(), &probe),
        super::Availability::NotInstalled(NotInstalled::AfterTrust)
    );
    let prepared = machine.prepare().unwrap();
    assert_eq!(Path::new(&prepared.command), machine.node);
    assert_eq!(prepared.args.last().unwrap(), "--stdio");
    assert!(Path::new(prepared.args.first().unwrap()).is_file());
    assert_eq!(machine.prepare().unwrap(), prepared);
    assert_eq!(machine.probes.get(), 2);
    assert_eq!(machine.installs.get(), 1);
}

#[test]
fn a_complete_path_installation_does_not_run_an_earlier_shim() {
    let mut machine = Machine::new();
    machine.direct_on_path = true;
    assert_eq!(Path::new(&machine.prepare().unwrap().command), machine.node);
    assert_eq!(machine.probes.get(), 0);
    assert_eq!(machine.installs.get(), 1);
}

#[test]
fn invalid_shim_results_never_become_installer_commands() {
    let mut machine = Machine::new();
    for bad in [
        b"node.exe".to_vec(),
        format!("{}\nsecond", machine.node.display()).into_bytes(),
        machine.shim.to_string_lossy().as_bytes().to_vec(),
        machine
            .home
            .path()
            .join("node.exe")
            .to_string_lossy()
            .as_bytes()
            .to_vec(),
        vec![0xff],
        Vec::new(),
    ] {
        machine.response = Ok(bad);
        assert!(machine.prepare().is_err());
    }
    for error in [InstallError::Timeout, InstallError::Cancelled] {
        machine.response = Err(error);
        assert_eq!(machine.prepare(), Err(error));
    }
    assert_eq!(machine.installs.get(), 0);
}

#[test]
fn cached_server_can_start_with_only_node_after_npm_is_removed() {
    let mut machine = Machine::new();
    let initial = machine.prepare().unwrap();
    machine.shim = machine.node.clone();
    fs::remove_file(
        machine
            .node
            .with_file_name("node_modules/npm/bin/npm-cli.js"),
    )
    .unwrap();
    assert_eq!(machine.prepare().unwrap(), initial);
    assert_eq!(machine.probes.get(), 1);
    assert_eq!(machine.installs.get(), 1);
}

#[test]
fn node_without_npm_cannot_install_and_preserves_unrelated_program_lookups() {
    let root = tempfile::tempdir().unwrap();
    let path = std::env::join_paths([root.path()]).unwrap();
    let probe = Probe::new(None, Some(path));
    let stop = AtomicBool::new(false);
    let node = root.path().join("node.exe");
    fs::write(&node, "fixture").unwrap();
    assert!(matches!(
        super::windows_node::available(&probe),
        Err(InstallError::Missing(_))
    ));
    let runtime = super::windows_node::Runtime::resolve(&probe, root.path(), &stop).unwrap();
    assert_eq!(runtime.program(&["node"], "missing node"), Ok(node));
    assert_eq!(
        runtime.program(&["python"], "missing python"),
        Err(InstallError::Missing("missing python"))
    );
}
