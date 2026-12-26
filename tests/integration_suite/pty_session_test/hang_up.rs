//! Purpose: A terminal that hangs up ends ffm, and whatever it started, cleanly.

use super::*;

/// Hanging up while a `:` command runs: `isatty` on a hung-up terminal fails,
/// which used to read as "not a terminal, leave it to crossterm". crossterm
/// then read the dead terminal forever at 100% CPU, the command's timeout
/// never came round, and its process group outlived ffm.
#[test]
fn a_terminal_that_hangs_up_during_a_shell_command_stops_it_and_ends_ffm() {
    let mut ffm = Ffm::start();
    let group = start_command(&mut ffm, ":");

    ffm.hang_up();

    assert_command_and_ffm_ended(&mut ffm, group);
}

/// `tmux kill-session`, a closed window, a dropped SSH link: the terminal's
/// owner sends SIGHUP as well as hanging up. ffm died of that signal on the
/// spot, and the command typed on its command line, in a process group of
/// its own that nothing told about the hang-up, ran on under init.
#[test]
fn a_hang_up_signal_during_a_command_stops_it_and_ends_ffm() {
    let mut ffm = Ffm::start();
    let group = start_command(&mut ffm, "");

    ffm.signal(Signal::HUP);
    ffm.hang_up();

    assert_command_and_ffm_ended(&mut ffm, group);
}

/// A command that ignores SIGHUP is not left behind either: once the grace
/// period is over, its whole group gets SIGKILL. `sleep` inherits the ignored
/// signal from the shell, so only the kill can end it.
#[test]
fn a_command_that_ignores_the_hang_up_is_killed_after_a_grace_period() {
    let mut ffm = Ffm::start();
    let group = start_command(&mut ffm, "trap '' HUP; ");

    ffm.signal(Signal::HUP);
    ffm.hang_up();

    assert_command_and_ffm_ended(&mut ffm, group);
}

/// A frame larger than the pty queue blocks the first draw until we drain
/// it. Close the terminal there, before the first input poll can run.
#[test]
fn a_hang_up_during_the_first_draw_ends_ffm_cleanly() {
    let (terminal, device) = open_pty();
    let size = Winsize {
        ws_row: 200,
        ws_col: 240,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    tcsetwinsize(&terminal, size).expect("large terminal");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut reader = terminal.try_clone().expect("frame reader");
    let mut ffm = Ffm::spawn(
        TempDir::new().expect("sandbox"),
        &path,
        &[],
        &[],
        (terminal, device),
    );

    wait_for_draw_start(&mut reader, &mut ffm.screen);
    drop(reader);
    ffm.hang_up();
    assert_ended_cleanly(&mut ffm);
}

fn wait_for_draw_start(reader: &mut File, prefix: &mut Vec<u8>) {
    let mut chunk = [0; 64];
    let start = Instant::now();
    while !contains(prefix, b"\x1b[?2026h") {
        assert!(start.elapsed() < PATIENCE, "first draw never started");
        match reader.read(&mut chunk) {
            Ok(0) => panic!("ffm exited before drawing"),
            Ok(n) => prefix.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => panic!("reading first frame: {e}"),
        }
    }
}

/// Waiting for a key, ffm sits in `poll(2)`, which sees the hang-up. What
/// followed was the failure: restoring the dead terminal fails, and printing
/// that failure onto it panicked.
#[test]
fn a_terminal_that_hangs_up_while_ffm_waits_for_a_key_ends_it_cleanly() {
    let mut ffm = Ffm::start();

    ffm.hang_up();

    assert_ended_cleanly(&mut ffm);
}

/// Caught, the signals still end the session, even with the terminal up:
/// SIGHUP as a hang-up does, SIGTERM as the request to stop it is.
#[test]
fn a_hang_up_or_terminate_signal_ends_an_idle_ffm_cleanly() {
    for signal in [Signal::HUP, Signal::TERM] {
        let mut ffm = Ffm::start();

        ffm.signal(signal);

        assert_ended_cleanly(&mut ffm);
    }
}

/// Wait for a member of the shell's process group to announce itself. The
/// descendant writes the marker so the shell has already finished forking it.
fn start_command(ffm: &mut Ffm, prefix: &str) -> Pid {
    let pid_file = ffm.work().join("shell.pid");
    let command =
        format!("{prefix}sh -c 'echo \"$1\" > shell.pid; exec sleep 301' ffm-ready \"$$\"; :\r");
    ffm.type_keys(command.as_bytes());
    let started = ffm.wait_for(PATIENCE, |ffm| {
        read_group(&pid_file).is_some() || ffm.process.try_wait().expect("ffm status").is_some()
    });
    started
        .and_then(|_| read_group(&pid_file))
        .unwrap_or_else(|| {
            panic!(
                "the shell's descendant never started, ffm status {:?}, PTY tail: {:?}",
                ffm.process.try_wait().expect("ffm status"),
                ffm.screen_tail()
            )
        })
}

/// ffm ended the way F10 ends it, and took the command's group with it.
fn assert_command_and_ffm_ended(ffm: &mut Ffm, group: Pid) {
    let started = Instant::now();
    let status = ffm.wait_for_exit();
    let group_gone = ffm.wait_for(HANG_UP, |_| test_kill_process_group(group).is_err());
    if group_gone.is_none() {
        // A failed test must still clean up its shell group.
        #[expect(
            clippy::let_underscore_must_use,
            reason = "best-effort cleanup before reporting a test failure"
        )]
        let _ = kill_process_group(group, Signal::KILL);
    }
    assert!(
        status.is_some_and(|value| value.success()) && group_gone.is_some(),
        "after terminal hang-up, ffm {} status {status:?}, shell group {group:?} disappearance {group_gone:?}, elapsed {:?}, PTY tail: {:?}",
        ffm.process.id(),
        started.elapsed(),
        ffm.screen_tail(),
    );
}

fn assert_ended_cleanly(ffm: &mut Ffm) {
    let status = ffm.wait_for_exit();
    assert!(
        status.is_some_and(|value| value.success()),
        "ffm {} status after terminal hang-up: {status:?}, PTY tail: {:?}",
        ffm.process.id(),
        ffm.screen_tail(),
    );
}

/// The outer shell's PID, which is also the ID of the group FFM created.
fn read_group(path: &Path) -> Option<Pid> {
    let text = fs::read_to_string(path).ok()?;
    Pid::from_raw(text.trim().parse().ok()?)
}
