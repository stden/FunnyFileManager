//! Purpose: A terminal that hangs up ends ffm, and whatever it started, cleanly.

use super::*;

/// Hanging up while a `:` command runs: `isatty` on a hung-up terminal fails,
/// which used to read as "not a terminal, leave it to crossterm". crossterm
/// then read the dead terminal forever at 100% CPU, the command's timeout
/// never came round, and its process group outlived ffm.
#[test]
fn a_terminal_that_hangs_up_during_a_shell_command_stops_it_and_ends_ffm() {
    let mut ffm = Ffm::start();
    let group = start_command(&mut ffm, b":echo $$ > shell.pid; sleep 30\r");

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
    let group = start_command(&mut ffm, b"echo $$ > shell.pid; sleep 301\r");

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
    let group = start_command(&mut ffm, b"trap '' HUP; echo $$ > shell.pid; sleep 301\r");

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

    wait_for_draw_start(&mut reader);
    drop(reader);
    ffm.hang_up();
    assert_ended_cleanly(ffm.wait_for_exit());
}

fn wait_for_draw_start(reader: &mut File) {
    let mut prefix = Vec::new();
    let mut chunk = [0; 64];
    let start = Instant::now();
    while !contains(&prefix, b"\x1b[?2026h") {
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

    assert_ended_cleanly(ffm.wait_for_exit());
}

/// Caught, the signals still end the session, even with the terminal up:
/// SIGHUP as a hang-up does, SIGTERM as the request to stop it is.
#[test]
fn a_hang_up_or_terminate_signal_ends_an_idle_ffm_cleanly() {
    for signal in [Signal::HUP, Signal::TERM] {
        let mut ffm = Ffm::start();

        ffm.signal(signal);

        assert_ended_cleanly(ffm.wait_for_exit());
    }
}

/// Type `command`, which writes the process group of its shell to
/// `shell.pid`, and wait until it has.
fn start_command(ffm: &mut Ffm, command: &[u8]) -> Pid {
    let pid_file = ffm.work().join("shell.pid");
    ffm.type_keys(command);
    let started = ffm.wait_for(PATIENCE, |_| read_group(&pid_file).is_some());
    started
        .and_then(|_| read_group(&pid_file))
        .expect("the shell never started")
}

/// ffm ended the way F10 ends it, and took the command's group with it.
fn assert_command_and_ffm_ended(ffm: &mut Ffm, group: Pid) {
    let status = ffm.wait_for_exit();
    let group_gone = ffm.wait_for(HANG_UP, |_| test_kill_process_group(group).is_err());
    // A failed run must not leave the command behind either. After a passing
    // one the group is already gone, and the kill fails as it should.
    #[expect(
        clippy::let_underscore_must_use,
        reason = "best-effort cleanup: either outcome is fine; drop() of a Copy result is a no-op"
    )]
    let _ = kill_process_group(group, Signal::KILL);

    assert_ended_cleanly(status);
    assert!(group_gone.is_some(), "the shell command outlived ffm");
}

fn assert_ended_cleanly(status: Option<ExitStatus>) {
    let status = status.expect("ffm kept running after its terminal hung up");
    assert!(
        status.success(),
        "a hang-up ends the session the way F10 does, not as a failure: {status}"
    );
}

/// The process group the shell wrote down: `$$` of `sh -c`, which ffm starts
/// as the leader of its own group.
fn read_group(path: &Path) -> Option<Pid> {
    let text = fs::read_to_string(path).ok()?;
    Pid::from_raw(text.trim().parse().ok()?)
}
