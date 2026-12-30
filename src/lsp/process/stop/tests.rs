//! Purpose: A stopped reader takes what the server left behind and nothing endless.

use super::*;
use std::io::Write;

#[test]
fn output_written_before_the_stop_is_still_read() {
    let (output, mut server) = io::pipe().unwrap();
    let mut stop = Stop::new().unwrap();
    let mut reader = stop.guard(output).unwrap();
    server.write_all(b"last words").unwrap();
    stop.signal();

    let mut text = String::new();
    reader.read_to_string(&mut text).unwrap();

    assert_eq!(text, "last words");
    // The pipe never ended: `server` is still open here.
    drop(server);
}

#[test]
fn a_reader_already_waiting_is_released_by_the_stop() {
    let (output, server) = io::pipe().unwrap();
    let mut stop = Stop::new().unwrap();
    let mut reader = stop.guard(output).unwrap();
    let waiting = std::thread::spawn(move || reader.read(&mut [0; 8]).unwrap());

    stop.signal();

    assert_eq!(waiting.join().unwrap(), 0);
    drop(server);
}

#[test]
fn a_writer_that_never_stops_cannot_hold_a_stopped_reader() {
    let source = std::fs::File::open("/dev/zero").unwrap();
    let mut stop = Stop::new().unwrap();
    let mut reader = stop.guard(source).unwrap();
    stop.signal();

    let read = io::copy(&mut reader, &mut io::sink()).unwrap();

    let limit = u64::try_from(LEFTOVER_LIMIT).unwrap();
    assert!((limit..2 * limit).contains(&read), "{read} bytes read");
}
