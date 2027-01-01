//! Purpose: Verify installer command isolation, failures, bounded waits, and cancellation.

use super::*;
use tempfile::TempDir;

#[test]
fn installers_receive_literal_arguments_and_the_managed_directory() {
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python");
    command
        .args([
            "-c",
            "import os,sys; print(os.getcwd()); print(sys.argv[1])",
            "a & b",
        ])
        .current_dir(root.path());
    let output = run(&mut command, &AtomicBool::new(false)).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("a & b"));
    assert!(text.contains(&*root.path().to_string_lossy()));
}

#[test]
fn cancellation_and_deadlines_terminate_a_silent_installer() {
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python");
    command
        .args(["-c", "import time; time.sleep(30)"])
        .current_dir(root.path());
    let started = Instant::now();
    assert_eq!(
        run_until(&mut command, &AtomicBool::new(false), started).unwrap_err(),
        InstallError::Timeout
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(
        run(&mut command, &AtomicBool::new(true)).unwrap_err(),
        InstallError::Cancelled
    );
}

#[test]
fn exit_failures_and_missing_programs_are_errors() {
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python");
    command
        .args(["-c", "raise SystemExit(23)"])
        .current_dir(root.path());
    assert_eq!(
        run(&mut command, &AtomicBool::new(false)).unwrap_err(),
        InstallError::Command
    );
    assert!(matches!(
        run(
            &mut Command::new(root.path().join("absent")),
            &AtomicBool::new(false)
        ),
        Err(InstallError::Io(_))
    ));
}

#[test]
fn excessive_installer_output_is_bounded_and_terminates_the_command() {
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python");
    command
        .args([
            "-c",
            "import sys,time; sys.stdout.write('x'*2000000); sys.stdout.flush(); time.sleep(30)",
        ])
        .current_dir(root.path());
    assert_eq!(
        run(&mut command, &AtomicBool::new(false)),
        Err(InstallError::Command)
    );
}

#[test]
fn failure_line_keeps_the_first_nonempty_installer_line() {
    use std::io::Cursor;
    assert_eq!(
        failure_line(&mut Cursor::new(
            b"\n\nnpm ERR! 404 not found\nmore\n".to_vec()
        )),
        Some("npm ERR! 404 not found".to_owned())
    );
    assert_eq!(failure_line(&mut Cursor::new(b"   \n\n".to_vec())), None);

    let out = tempfile::tempfile().unwrap();
    let mut err = tempfile::tempfile().unwrap();
    std::io::Write::write_all(&mut err, b"installer failed loudly\n").unwrap();
    out.set_len(OUTPUT_LIMIT + 1).unwrap();
    assert_eq!(
        check_output_size(&out, &mut err),
        Err(InstallError::Command)
    );
    assert_eq!(noted(InstallError::Worker, &mut err), InstallError::Worker);
}

#[test]
fn stderr_stays_out_of_the_returned_output() {
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python");
    command
        .args([
            "-c",
            "import sys; sys.stderr.write('\\nsecret failure\\n'); sys.stdout.write('ok')",
        ])
        .current_dir(root.path());
    let output = run(&mut command, &AtomicBool::new(false)).unwrap();
    assert_eq!(output, b"ok");
}

#[test]
fn excessive_output_is_rejected_even_when_the_producer_exits_immediately() {
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python");
    command
        .args(["-c", "import sys; sys.stdout.write('x'*2000000)"])
        .current_dir(root.path());
    assert_eq!(
        run(&mut command, &AtomicBool::new(false)),
        Err(InstallError::Command)
    );
}

#[test]
fn cancelling_a_running_installer_closes_its_owned_resources() {
    use std::sync::{atomic::Ordering, Arc};
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python");
    command.args(["-c", "import socket,time; from pathlib import Path; s=socket.socket(); s.bind(('127.0.0.1',0)); s.listen(); Path('port').write_text(str(s.getsockname()[1])); time.sleep(30)"]).current_dir(root.path());
    let stop = Arc::new(AtomicBool::new(false));
    let cancelled = Arc::clone(&stop);
    let worker = std::thread::spawn(move || run(&mut command, &cancelled));
    let port = wait_for_port(&root.path().join("port"));
    let address = (std::net::Ipv4Addr::LOCALHOST, port);
    assert!(std::net::TcpStream::connect(address).is_ok());
    let started = Instant::now();
    stop.store(true, Ordering::Release);
    assert_eq!(worker.join().unwrap(), Err(InstallError::Cancelled));
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(std::net::TcpStream::connect(address).is_err());
}

fn wait_for_port(path: &std::path::Path) -> u16 {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(port) = text.parse() {
                return port;
            }
        }
        assert!(
            Instant::now() < deadline,
            "installer must acquire the resource"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_command_failure_keeps_its_diagnostic_output_available() {
    use std::io::Write;
    let mut errors = tempfile::tempfile().unwrap();
    errors
        .write_all(b"package manager failed\nmore detail")
        .unwrap();
    assert_eq!(
        noted(InstallError::Command, &mut errors),
        InstallError::Command
    );
    assert_eq!(
        failure_line(&mut errors).as_deref(),
        Some("package manager failed")
    );
}

mod errors;
