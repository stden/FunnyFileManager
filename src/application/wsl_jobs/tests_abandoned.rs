//! Purpose: a worker whose results nobody reads stops taking requests.

use super::*;
use crate::models::WslOperation;
use std::thread;

struct Refusing;

impl WslBackend for Refusing {
    fn execute(&self, _: &WslOperation) -> Result<WslOutput, String> {
        Err("no distribution in test".to_owned())
    }
}

#[test]
fn a_worker_whose_results_are_dropped_stops_taking_requests() {
    let Worker {
        requests, results, ..
    } = spawn(Arc::new(Refusing)).expect("worker thread");
    drop(results);
    let deadline = Instant::now() + Duration::from_secs(5);

    while requests
        .send(WslRequest {
            id: WslRequestId::new(1),
            operation: WslOperation::Refresh,
            description_names: Vec::new(),
        })
        .is_ok()
    {
        assert!(Instant::now() < deadline, "the worker kept taking requests");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn missing_distribution_root_reports_which_path_could_not_be_opened() {
    struct Missing(std::path::PathBuf);
    impl WslBackend for Missing {
        fn execute(&self, _: &WslOperation) -> Result<WslOutput, String> {
            Ok(WslOutput::Root(self.0.clone()))
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let request = WslRequest {
        id: WslRequestId::new(1),
        operation: WslOperation::Refresh,
        description_names: Vec::new(),
    };
    let path = dir.path().join("missing-root");
    let result = execute_request(&Missing(path.clone()), &request);
    assert!(matches!(result, Err(error) if error.contains(path.to_str().unwrap())));
}
