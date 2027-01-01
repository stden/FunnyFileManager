//! Purpose: Alt+F9 negotiates terminal height and reports the host's answer.

use super::*;

const ALT_F9: &[u8] = b"\x1b[20;3~";
const CURSOR_QUERY: &[u8] = b"\x1b[6n";
const ACCEPTED: &[u8] = b"Video mode: 25 rows";

#[test]
fn an_ignored_resize_is_reported_after_the_terminal_settles() {
    let mut ffm = Ffm::start();
    ffm.screen.clear();
    ffm.type_keys(ALT_F9);
    assert!(
        ffm.wait_for(PATIENCE, |ffm| contains(&ffm.screen, b"\x1b[8;50;100t"))
            .is_some(),
        "Alt+F9 must request 50 rows from a 30-row terminal"
    );
    assert!(
        ffm.wait_for(PATIENCE, |ffm| {
            contains(&ffm.screen, b"Video mode: asked for 50 rows")
        })
        .is_some(),
        "an ignored request must explain the terminal's actual height: {}",
        String::from_utf8_lossy(&ffm.screen)
    );
    assert!(ffm.quit().expect("ffm exits").success());
}

#[test]
fn a_terminal_that_accepts_the_request_reports_its_new_height() {
    let mut ffm = start_tall();
    ffm.screen.clear();
    ffm.type_keys(ALT_F9);
    assert!(
        ffm.wait_for(PATIENCE, |ffm| contains(&ffm.screen, b"\x1b[8;25;100t"))
            .is_some(),
        "Alt+F9 must request 25 rows from a tall terminal"
    );
    accept_resize(&mut ffm);
    assert!(ffm.quit().expect("ffm exits").success());
}

fn start_tall() -> Ffm {
    let (terminal, device) = open_pty();
    tcsetwinsize(
        &terminal,
        Winsize {
            ws_row: 40,
            ws_col: 100,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .expect("start with a tall terminal");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut ffm = Ffm::spawn(
        TempDir::new().expect("sandbox"),
        &path,
        &[],
        &[],
        (terminal, device),
    );
    ffm.wait_for_first_frame();
    ffm
}

fn accept_resize(ffm: &mut Ffm) {
    let mut boundary = ffm.screen.len();
    // Alt+F9 polls the terminal size itself. The test only has to set it.
    ffm.resize(100, 25);
    let painted = ffm.wait_for(PATIENCE, |ffm| {
        // Clearing and resizing the frame can each ask where the cursor is.
        // Answer each new query before waiting for the accepted-height status.
        if let Some(offset) = ffm.screen[boundary..]
            .windows(CURSOR_QUERY.len())
            .position(|bytes| bytes == CURSOR_QUERY)
        {
            boundary += offset + CURSOR_QUERY.len();
            ffm.type_keys(b"\x1b[1;1R");
        }
        contains(&ffm.screen, ACCEPTED)
    });
    assert!(
        painted.is_some(),
        "the status must confirm that the terminal accepted the resize, PTY tail: {:?}",
        ffm.screen_tail()
    );
}
