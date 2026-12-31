//! Purpose: Exercise cancellation while the transfer worker is waiting for I/O.

use super::*;

struct CancelOnPaint {
    owner: thread::ThreadId,
    host: crate::terminal::headless::HeadlessHost,
}

impl Painter for CancelOnPaint {
    fn paint(&mut self, snapshot: &Snapshot) {
        assert_eq!(thread::current().id(), self.owner);
        assert_eq!(snapshot.operation, Operation::Copy);
        self.host.cancel();
    }
}

#[test]
fn the_terminal_can_cancel_a_worker_waiting_for_its_first_progress_report() {
    let owner = thread::current().id();
    let host = crate::terminal::headless::HeadlessHost::new();
    let _host = host.enter();
    assert!(!progress::background_transfers());
    let session = progress::install_session(Box::new(CancelOnPaint { owner, host }));
    assert!(progress::background_transfers());

    let outcome = run(Purpose::Copy, &[PathBuf::from("pending.bin")], || {
        assert_ne!(thread::current().id(), owner);
        let deadline = Instant::now() + Duration::from_secs(5);
        while !progress::transfer_is_cancelled() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        progress::transfer_checkpoint()
    })
    .expect("worker started");

    let error = outcome.expect_err("Esc was polled");
    assert!(progress::is_transfer_cancellation(&error));
    assert_eq!(error.to_string(), "transfer cancelled");
    assert!(progress::take_painted());
    drop(session);
    assert!(!progress::background_transfers());
}

#[test]
fn a_worker_panic_returns_a_transfer_error() {
    let result: io::Result<()> = run_worker(
        initial_snapshot(Purpose::Move, &[PathBuf::from("pending.bin")]),
        || panic!("injected worker panic"),
        |_| false,
    );

    assert_eq!(
        result.expect_err("worker error").to_string(),
        "file transfer worker stopped unexpectedly"
    );
}

#[test]
fn a_worker_start_failure_leaves_the_files_untouched() -> io::Result<()> {
    use crate::{copy::CopyPrompt, ops};
    use std::fs;

    let source = tempfile::tempdir()?;
    let destination = tempfile::tempdir()?;
    let original = source.path().join("file.bin");
    fs::write(&original, b"original")?;
    let mut app =
        super::super::tests_progress::app_on(source.path(), "file.bin", destination.path());
    let host = crate::terminal::headless::HeadlessHost::new();
    let _progress = progress::install_session(Box::new(CancelOnPaint {
        owner: thread::current().id(),
        host,
    }));

    REFUSE_WORKER.set(true);
    ops::handle_move(&mut app)?;
    assert!(matches!(
        app.status,
        crate::status::Status::MovedWithErrors { count: 0, .. }
    ));

    REFUSE_WORKER.set(true);
    ops::copy_with(&mut app, &CopyPrompt::new("file.bin", destination.path()));
    assert!(matches!(
        app.status,
        crate::status::Status::CopiedWithErrors { count: 0, .. }
    ));
    assert_eq!(fs::read(original)?, b"original");
    assert!(!destination.path().join("file.bin").exists());
    Ok(())
}

struct CancelWhen {
    flag: Arc<AtomicBool>,
    ready: fn(&Snapshot) -> bool,
}

impl Painter for CancelWhen {
    fn paint(&mut self, snapshot: &Snapshot) {
        if (self.ready)(snapshot) {
            self.flag.store(true, Ordering::Relaxed);
        }
    }
}

#[test]
fn writing_through_an_existing_inode_finishes_after_cancellation() -> io::Result<()> {
    use std::fs;

    let folder = tempfile::tempdir()?;
    let source = folder.path().join("source.bin");
    let destination = folder.path().join("destination.bin");
    fs::write(&source, b"new data")?;
    fs::write(&destination, b"old content")?;
    let cancelled = Arc::new(AtomicBool::new(false));
    let _scope = progress::transfer_scope(Some(Arc::clone(&cancelled)));
    let _painter = progress::install_with(
        Box::new(CancelWhen {
            flag: cancelled,
            ready: |snapshot| snapshot.done.bytes > 0,
        }),
        Duration::ZERO,
    );
    let _run = progress::begin(Operation::Copy, &[]);

    crate::utils::rewrite_file(
        &fs::File::open(source)?,
        &destination,
        crate::utils::CopyRules::PLAIN,
    )?;

    assert_eq!(fs::read(destination)?, b"new data");
    assert!(progress::transfer_is_cancelled());
    Ok(())
}

struct SeenByTerminal(Arc<AtomicBool>);

impl Painter for SeenByTerminal {
    fn paint(&mut self, snapshot: &Snapshot) {
        if snapshot.current == std::path::Path::new("worker.bin") {
            self.0.store(true, Ordering::Relaxed);
        }
    }
}

#[test]
fn a_progress_report_from_the_worker_reaches_the_terminal() {
    let seen = Arc::new(AtomicBool::new(false));
    let seen_by_worker = Arc::clone(&seen);
    let _painter = progress::install_with(Box::new(SeenByTerminal(seen)), Duration::ZERO);

    let arrived = run_worker(
        initial_snapshot(Purpose::Move, &[PathBuf::from("pending.bin")]),
        move || {
            let _run = progress::begin(Operation::Move, &[PathBuf::from("worker.bin")]);
            // The first frame is due one interval after the start.
            thread::sleep(progress::SHOWN_EVERY);
            progress::tick();
            let deadline = Instant::now() + Duration::from_secs(5);
            while !seen_by_worker.load(Ordering::Relaxed) && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(5));
            }
            seen_by_worker.load(Ordering::Relaxed)
        },
        |_| false,
    )
    .expect("worker started");

    assert!(arrived);
}

mod merge;
