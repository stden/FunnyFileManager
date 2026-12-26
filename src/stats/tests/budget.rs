//! Unit tests: a budget spends entries until they run out, then names the limit that stopped it.

use super::*;

#[test]
fn a_budget_spends_its_entries_and_then_names_them_as_the_stop() {
    let mut budget = Budget::new(2, None);
    assert!(budget.spend());
    assert!(budget.spend());
    assert_eq!(budget.stop(), None, "nothing refused yet");
    assert!(!budget.spend());
    assert_eq!(budget.stop(), Some(Stop::Entries));
}

#[test]
fn a_spent_budget_stays_spent() {
    let mut budget = Budget::new(0, None);
    assert!(!budget.spend());
    assert!(!budget.spend());
    assert_eq!(budget.stop(), Some(Stop::Entries));
}

#[test]
fn a_zero_time_budget_names_time_as_the_stop() {
    let mut budget = Budget::new(1_000, Some(Duration::ZERO));
    assert!(!budget.spend());
    assert_eq!(budget.stop(), Some(Stop::Time));
}

#[test]
fn a_generous_time_budget_never_stops_a_short_walk() {
    let mut budget = Budget::new(5, Some(Duration::from_secs(60)));
    for _ in 0..5 {
        assert!(budget.spend());
    }
    assert_eq!(budget.stop(), None);
}

#[test]
fn cancelled_walk_returns_none_and_does_not_cache_partial_result() {
    let dir = tree(&[("a.txt", 12), ("sub/b.txt", 30)]);
    let cancel = Arc::new(AtomicBool::new(true));
    assert!(analyse_cancellable(dir.path(), &cancel).is_none());
    let full = analyse(dir.path());
    assert_eq!(full.total.bytes(), 42);
    assert_eq!(full.files, 2);
}

#[test]
fn a_cancelled_budget_stops_even_with_entries_remaining() {
    let flag = Arc::new(AtomicBool::new(true));
    let mut budget = Budget::with_cancel(100, None, flag);
    assert!(!budget.spend());
    assert_eq!(budget.stop(), Some(Stop::Cancelled));
    let live = Arc::new(AtomicBool::new(false));
    let mut timed = Budget::with_cancel(1, Some(Duration::from_secs(60)), live);
    assert!(timed.spend());
    assert_eq!(timed.stop(), None);
}
