//! Unit tests for the buffered copy loop.

use super::*;

/// Records the size of every `write` it is handed.
#[derive(Default)]
struct Counting {
    writes: Vec<usize>,
    bytes: Vec<u8>,
}

impl Write for Counting {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.writes.push(data.len());
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_big_file_is_written_in_buffer_sized_pieces() {
    let source: Vec<u8> = (0..=250_u8).cycle().take(9 * 1024 * 1024 + 123).collect();
    let mut output = Counting::default();
    let mut reports = Vec::new();

    copy(
        u64::try_from(source.len()).expect("length"),
        source.as_slice(),
        &mut output,
        |n| {
            reports.push(n);
        },
    )
    .expect("copy");

    assert_eq!(output.bytes, source);
    let (last, full) = output.writes.split_last().expect("writes");
    let small = full.iter().any(|len| *len < MAX_COPY_BUFFER_BYTES);
    assert!(!small, "first write: {:?}", full.first());
    assert!(*last > 0);
    assert_eq!(
        reports.iter().sum::<u64>(),
        u64::try_from(source.len()).expect("length")
    );
    assert!(reports.iter().all(|n| *n <= PROGRESS_CHUNK), "{reports:?}");
}

/// Hands out at most `step` bytes per `read` and is interrupted once.
struct Trickle<'a> {
    left: &'a [u8],
    step: usize,
    interrupted: bool,
}

impl Read for Trickle<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if !std::mem::replace(&mut self.interrupted, true) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let len = self.step.min(into.len());
        let cap = into.get_mut(..len).unwrap_or_default();
        self.left.read(cap)
    }
}

#[test]
fn short_and_interrupted_reads_lose_nothing_and_an_empty_file_reports_nothing() {
    let source = vec![7_u8; 100_000];
    let trickle = Trickle {
        left: &source,
        step: 333,
        interrupted: false,
    };
    let mut output = Counting::default();
    copy(
        u64::try_from(source.len()).expect("length"),
        trickle,
        &mut output,
        |_| {},
    )
    .expect("copy");
    assert_eq!(output.bytes, source);
    assert_eq!(output.writes, [source.len()]);

    let mut reports = 0;
    copy(0, io::empty(), &mut Counting::default(), |_| reports += 1).expect("empty");
    assert_eq!(reports, 0);
}

struct Broken;

impl Read for Broken {
    fn read(&mut self, _into: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::PermissionDenied.into())
    }
}

#[test]
fn a_read_error_stops_the_copy() {
    let outcome = copy(1, Broken, &mut Counting::default(), |_| {});
    let kind = outcome.map_err(|error| error.kind());
    assert_eq!(kind, Err(io::ErrorKind::PermissionDenied));
}
