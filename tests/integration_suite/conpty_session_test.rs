//! Purpose: Run the real `ffm` binary on a Windows `ConPTY` pseudo-console to
//! exercise `main`, `bootstrap`, `CrosstermOps`, `video_mode`, `typeahead`,
//! and live `recording` input end-to-end.
#![cfg(windows)]

use std::process::Command;
use std::time::Duration;

use tempfile::TempDir;

mod harness;

use harness::{contains, ConPtyFfm, PATIENCE};

fn profile_installer(home: &TempDir) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ffm"));
    command.arg("--install-terminal-profile");
    for key in [
        "APPDATA",
        "LOCALAPPDATA",
        "USERPROFILE",
        "HOME",
        "XDG_CONFIG_HOME",
    ] {
        command.env(key, home.path());
    }
    command
}

#[test]
fn terminal_profile_installer_uses_the_saved_font_without_opening_a_session() {
    let home = TempDir::new().expect("profile sandbox");
    let settings = home.path().join("ffm/settings.yaml");
    let fragment = home
        .path()
        .join("Microsoft/Windows Terminal/Fragments/FunnyFileManager/profile.json");
    let mut command = profile_installer(&home);
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    for (value, expected) in [
        (None, Some(16)),
        (Some("20"), Some(20)),
        (Some("system"), None),
    ] {
        if let Some(value) = value {
            std::fs::write(&settings, format!("options: {{FontSize: {value}}}\n")).unwrap();
        }
        assert!(command.output().unwrap().status.success());
        let json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&fragment).unwrap()).unwrap();
        assert_eq!(json["profiles"][0]["font"]["size"].as_u64(), expected);
    }
    let before = std::fs::read(&fragment).unwrap();
    std::fs::write(settings, "options: {FontSize: 7}\n").unwrap();
    assert!(!command.output().unwrap().status.success());
    assert_eq!(std::fs::read(fragment).unwrap(), before);
}

#[test]
fn terminal_profile_installer_defaults_missing_options_and_requires_a_destination() {
    let home = TempDir::new().unwrap();
    let settings = home.path().join("ffm/settings.yaml");
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(settings, "options: {}\n").unwrap();
    let fragment = home
        .path()
        .join("Microsoft/Windows Terminal/Fragments/FunnyFileManager/profile.json");
    let mut command = profile_installer(&home);
    for app_data in [home.path().as_os_str(), std::ffi::OsStr::new("")] {
        let output = command.env("APPDATA", app_data).output().unwrap();
        assert!(output.status.success());
        let json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&fragment).unwrap()).unwrap();
        assert_eq!(json["profiles"][0]["font"]["size"], 16);
        std::fs::remove_file(&fragment).unwrap();
    }
    let missing = command.env_remove("LOCALAPPDATA").output().unwrap();
    assert!(!missing.status.success());
    assert!(!fragment.exists());
}

#[test]
fn cli_error_routes_report_to_stderr_and_exit_with_failure() {
    for args in [
        &["--automation", "--unknown"][..],
        &["--elevated-helper", "bad-pipe", "0"][..],
        &["--invalid-flag"][..],
    ] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ffm"));
        cmd.args(args);
        if let Some(prof) = std::env::var_os("LLVM_PROFILE_FILE") {
            cmd.env("LLVM_PROFILE_FILE", prof);
        }
        let out = cmd.output().expect("run ffm");
        assert!(!out.status.success(), "{args:?} unexpectedly succeeded");
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("ffm: "));
    }
}

#[test]
fn conpty_live_session_runs_program_pause_video_mode_typeahead_and_clean_exit() {
    let dir_blocker = TempDir::new().expect("blocker dir");
    let blocker_arg = dir_blocker.path().to_string_lossy().into_owned();
    let mut ffm = ConPtyFfm::start(25, &["--record", &blocker_arg]);
    assert!(ffm.wait_for(PATIENCE, |s| contains(s, b"recording disabled")));
    ffm.send(b"\x1b[20;3~");
    std::thread::sleep(Duration::from_millis(350));
    ffm.send(b"\x1b[F\r");
    assert!(ffm.wait_for(PATIENCE, |s| contains(s, b"Press any key to return to FFM")));
    ffm.clear_screen();
    ffm.send(b"x");
    assert!(ffm.wait_for(PATIENCE, |s| contains(s, b"Quit")));
    std::fs::write(
        ffm.work().join("wait.cmd"),
        "@echo off\r\nping -n 2 127.0.0.1 >nul\r\nmkdir ping_ok\r\n",
    )
    .expect("wait.cmd");
    ffm.clear_screen();
    // Full path: cmd.exe skips the working folder when NoDefaultCurrentDirectoryInExePath
    // is set, so a bare `wait.cmd` is not found there.
    let wait_cmd = ffm.work().join("wait.cmd");
    ffm.send(format!(":\"{}\"\rz", wait_cmd.display()).as_bytes());
    let ping_ok = ffm.work().join("ping_ok");
    assert!(ffm.wait_for(PATIENCE, |s| ping_ok.is_dir() && contains(s, b"ping_ok")));
    ffm.clear_screen();
    ffm.send(b":mkdir done_ok\r");
    let done = ffm.work().join("done_ok");
    assert!(ffm.wait_for(PATIENCE, |s| done.is_dir() && contains(s, b"done_ok")));
    assert!(ffm.quit(PATIENCE));
}

#[test]
fn conpty_tall_session_records_live_input_and_requests_compact_video_mode() {
    let rec_dir = TempDir::new().expect("rec dir");
    let rec_file = rec_dir.path().join("recorded_session.py");
    let rec_arg = rec_file.to_string_lossy().into_owned();
    let mut tall = ConPtyFfm::start(40, &["--record", &rec_arg]);
    tall.send(b"\x1b[20;3~");
    std::thread::sleep(Duration::from_millis(350));
    assert!(tall.quit(PATIENCE));
    assert!(rec_file.is_file());
}
