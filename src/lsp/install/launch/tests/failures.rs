//! Purpose: Java runtime probes that fail — cancellation and timeouts end the
//! search, and a runtime that cannot run is never offered as Java.

use super::*;

struct FailedRuntime {
    path: PathBuf,
    error: InstallError,
}

impl Environment for FailedRuntime {
    fn program(&self, _names: &[&str], _missing: &'static str) -> Result<PathBuf, InstallError> {
        Ok(self.path.clone())
    }

    fn run(&self, _command: &mut Command, _stop: &AtomicBool) -> Result<Vec<u8>, InstallError> {
        Err(self.error)
    }
}

#[test]
fn java_version_probes_preserve_cancellation_and_timeout() {
    let root = TempDir::new().unwrap();
    for error in [InstallError::Cancelled, InstallError::Timeout] {
        let environment = FailedRuntime {
            path: root.path().join("java"),
            error,
        };
        assert_eq!(java(&AtomicBool::new(false), &environment), Err(error));
    }
}

#[test]
fn a_runtime_that_cannot_execute_is_not_offered_as_java() {
    let root = TempDir::new().unwrap();
    let environment = FailedRuntime {
        path: root.path().join("java"),
        error: InstallError::Command,
    };
    assert!(matches!(
        java(&AtomicBool::new(false), &environment),
        Err(InstallError::Missing(_))
    ));
}

#[test]
fn java_major_accepts_plain_integer_versions() {
    assert_eq!(java_major("java 21"), Some(21));
}

struct MissingNode;
impl Environment for MissingNode {
    fn program(&self, _names: &[&str], missing: &'static str) -> Result<PathBuf, InstallError> {
        Err(InstallError::Missing(missing))
    }
    fn run(&self, _command: &mut Command, _stop: &AtomicBool) -> Result<Vec<u8>, InstallError> {
        Err(InstallError::Command)
    }
}

#[test]
fn node_launch_reports_missing_node_and_invalid_package_manifests() {
    let root = TempDir::new().unwrap();
    let stop = AtomicBool::new(false);
    let recipe = |pkg: &str| InstallRecipe::Npm {
        packages: vec![pkg.into()],
        package: pkg.into(),
        binary: "srv".into(),
    };
    let ok_env = FailedRuntime {
        path: root.path().join("node"),
        error: InstallError::Command,
    };
    assert!(matches!(
        for_recipe(&recipe("pkg"), root.path(), &stop, &MissingNode),
        Err(InstallError::Missing(_))
    ));
    let pkg_dir = root.path().join("node_modules/pkg");
    fs::create_dir_all(&pkg_dir).unwrap();
    assert!(for_recipe(&recipe("pkg"), root.path(), &stop, &ok_env).is_err());
    for bad_json in [
        b"{invalid".as_slice(),
        b"{}",
        br#"{"bin":{"other":"a.js"}}"#,
        br#"{"bin":"../escape.js"}"#,
        br#"{"bin":"missing.js"}"#,
    ] {
        fs::write(pkg_dir.join("package.json"), bad_json).unwrap();
        assert!(for_recipe(&recipe("pkg"), root.path(), &stop, &ok_env).is_err());
    }
    assert!(for_recipe(&recipe("../bad"), root.path(), &stop, &ok_env).is_err());
    assert!(template(root.path(), Path::new("/outside/path")).is_err());
}
