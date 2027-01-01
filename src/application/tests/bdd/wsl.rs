//! Acceptance steps for the WSL Distributions Manager (`WslManager`) with a fixture backend.

use std::collections::VecDeque;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crossterm::event::Event;
use cucumber::{given, then, when};
use ratatui::layout::Size;

use super::super::idle_render::backend::CountingBackend;
use super::{BehaviorWorld, Case};
use crate::models::{DistributionName, WslOperation, WslOutput};
use crate::wsl::WslBackend;

pub(super) struct FixtureWsl {
    root_dir: PathBuf,
    fail_updates: bool,
    recorded: Mutex<Vec<String>>,
}

impl FixtureWsl {
    fn new(root_dir: PathBuf, fail_updates: bool) -> Self {
        Self {
            root_dir,
            fail_updates,
            recorded: Mutex::new(Vec::new()),
        }
    }

    fn log_entries(&self) -> Vec<String> {
        self.recorded.lock().expect("lock recorded").clone()
    }
}

impl WslBackend for FixtureWsl {
    fn execute(&self, operation: &WslOperation) -> Result<WslOutput, String> {
        let label = match operation {
            WslOperation::Refresh => "refresh".to_owned(),
            WslOperation::Update => "update".to_owned(),
            WslOperation::UpdatePackages(dist) => format!("packages:{}", dist.as_str()),
            WslOperation::Open(dist) => format!("open:{}", dist.as_str()),
        };
        self.recorded.lock().expect("lock recorded").push(label);
        match operation {
            WslOperation::Refresh => Ok(WslOutput::Distributions(vec![
                DistributionName::new("Ubuntu").expect("Ubuntu"),
                DistributionName::new("Debian").expect("Debian"),
            ])),
            WslOperation::Update if self.fail_updates => {
                Err("WSL platform update failed".to_owned())
            }
            WslOperation::Update => Ok(WslOutput::Updated("WSL platform updated".to_owned())),
            WslOperation::UpdatePackages(dist) if self.fail_updates => {
                Err(format!("package update failed for {}", dist.as_str()))
            }
            WslOperation::UpdatePackages(dist) => Ok(WslOutput::PackagesUpdated(format!(
                "Packages updated in {}",
                dist.as_str()
            ))),
            WslOperation::Open(_) => Ok(WslOutput::Root(self.root_dir.clone())),
        }
    }
}

struct WslWaitQueue {
    events: VecDeque<Event>,
    screen: CountingBackend,
    wait_for: String,
    deadline: Instant,
}

impl crate::application::input::EventSource for WslWaitQueue {
    fn read(&mut self) -> io::Result<Option<Event>> {
        if let Some(event) = self.events.pop_front() {
            if let Event::Resize(width, height) = event {
                self.screen.resize(Size::new(width, height));
            }
            return Ok(Some(event));
        }
        if self.screen.text().contains(&self.wait_for) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "WSL wait complete",
            ));
        }
        if Instant::now() >= self.deadline {
            return Err(io::Error::other(format!(
                "WSL fixture timed out waiting for {:?}",
                self.wait_for
            )));
        }
        std::thread::sleep(Duration::from_millis(1));
        Ok(None)
    }

    fn try_read(&mut self) -> io::Result<Option<Event>> {
        Ok(self.events.pop_front())
    }
}

#[given(expr = "a fixture WSL backend with mode {word}")]
fn configure_fixture(world: &mut BehaviorWorld, mode: String) {
    let fail_updates = match mode.as_str() {
        "healthy" => false,
        "failing" => true,
        other => panic!("unknown WSL fixture mode {other}"),
    };
    let case = world.case();
    let wsl_root = case.root.path().join("wsl-ubuntu");
    std::fs::create_dir_all(&wsl_root).expect("create wsl fixture dir");
    std::fs::write(wsl_root.join("wsl-hello.txt"), "hello from wsl\n").expect("write wsl file");
    world.wsl = Some(Arc::new(FixtureWsl::new(wsl_root, fail_updates)));
}

#[when(expr = "I dispatch {string} against the WSL fixture waiting for {string}")]
fn run_against_wsl(world: &mut BehaviorWorld, keys: String, expected: String) {
    let backend = Arc::clone(world.wsl.as_ref().expect("wsl fixture"));
    let case = world.case();
    let events = keys.split_whitespace().map(Case::key).collect();
    let queue = WslWaitQueue {
        events,
        screen: case.screen.clone(),
        wait_for: expected,
        deadline: Instant::now() + Duration::from_secs(5),
    };
    let outcome = crate::application::run_loop(&mut case.terminal, &mut case.app, queue, backend);
    assert_eq!(outcome.unwrap_err().kind(), io::ErrorKind::Interrupted);
    case.paint();
}

#[then(expr = "the fixture WSL backend recorded {string}")]
fn assert_recorded(world: &mut BehaviorWorld, expected_csv: String) {
    let backend = world.wsl.as_ref().expect("wsl fixture");
    let expected: Vec<&str> = expected_csv.split(',').map(str::trim).collect();
    let actual = backend.log_entries();
    let refs: Vec<&str> = actual.iter().map(String::as_str).collect();
    assert_eq!(refs, expected);
}
