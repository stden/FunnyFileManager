//! Worker shutdown on a closed receiver and cancellation polling while idle.

use super::*;

#[test]
fn dropping_the_results_receiver_stops_workers() {
    let dir = tempfile::tempdir().unwrap();
    let targets = vec![("dir".into(), dir.path().to_owned()); 2];
    let (tx, rx) = mpsc::channel();
    drop(rx);
    let next = AtomicUsize::new(0);
    let cancelled = Arc::new(AtomicBool::new(false));
    std::thread::scope(|scope| spawn_worker(scope, &targets, &next, &cancelled, tx));
    assert_eq!(next.load(Ordering::Relaxed), 1);
}

#[test]
fn an_idle_scan_polls_again_and_observes_cancellation() {
    let (tx, rx) = mpsc::channel();
    let mut sender = Some(tx);
    let mut polls = 0;
    let cancelled = AtomicBool::new(false);
    collect_results(
        &rx,
        &cancelled,
        &mut || {
            polls += 1;
            if polls == 2 {
                drop(sender.take());
            }
            polls == 2
        },
        &mut Vec::new(),
    );
    assert_eq!(polls, 2);
    assert!(cancelled.load(Ordering::Relaxed));
}
