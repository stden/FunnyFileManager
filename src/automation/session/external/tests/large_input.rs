//! Purpose: Accept a paste larger than one input message while a program is running.
use super::*;

#[test]
fn a_paste_over_the_message_limit_is_accepted_by_a_running_child() {
    let host = HeadlessHost::new();
    #[cfg(windows)]
    let child = {
        let child = process::start(&host, "ping -n 30 127.0.0.1 >nul");
        process::wait_for_running(&host);
        child
    };
    #[cfg(unix)]
    let child = {
        let child = process::start(&host, "printf READY; exec sleep 30");
        process::wait_for_prompt(&host);
        child
    };
    let oversized = "x".repeat(MAX_INPUT_CHUNK + 1);
    assert_eq!(
        host.input(&oversized).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    input(&host, vec![Event::Paste(oversized)]).unwrap();
    host.cancel();
    assert_eq!(
        child.join().unwrap().unwrap_err().kind(),
        io::ErrorKind::Interrupted
    );
}
