use super::{cached_at, format, now, seconds_after_midnight};

#[test]
fn midnight_and_noon_are_written_twelve_not_zero() {
    assert_eq!(format(0), "12:00 AM");
    assert_eq!(format(12 * 3600), "12:00 PM");
}

#[test]
fn the_afternoon_counts_from_one_again() {
    assert_eq!(format(13 * 3600 + 5 * 60), " 1:05 PM");
    assert_eq!(format(23 * 3600 + 43 * 60), "11:43 PM");
}

#[test]
fn the_morning_reads_as_it_should() {
    assert_eq!(format(9 * 3600 + 7 * 60), " 9:07 AM");
    assert_eq!(format(11 * 3600 + 59 * 60), "11:59 AM");
}

/// Seconds never show: the clock is glanced at, and a ticking seconds field
/// redraws the bar sixty times a minute for no one.
#[test]
fn seconds_do_not_change_the_reading() {
    assert_eq!(format(9 * 3600 + 7 * 60), format(9 * 3600 + 7 * 60 + 59));
}

#[test]
fn every_minute_of_the_day_formats() {
    for minute in 0..24 * 60u64 {
        let text = format(minute * 60);
        assert_eq!(text.chars().count(), 8, "{text:?}");
        assert!(text.ends_with(" AM") || text.ends_with(" PM"), "{text:?}");
    }
}

/// The whole point of the module: the corner of the bar reads the *local*
/// hour. Compared against `jiff` directly rather than against a fixed string,
/// because the only thing worth pinning is that the two agree — on Windows
/// they did not, and the clock silently showed UTC.
///
/// This can only fail on a machine whose offset is nonzero: at offset zero
/// every local reading collapses into the UTC one, so no assertion built from
/// the system zone alone can see the fallback there.
#[test]
fn the_clock_reads_local_time_not_utc() {
    super::set_test_time(None);
    let at = jiff::ZonedDateTime::now();
    let seconds = seconds_after_midnight(&at);
    let expected = format(seconds);
    // A minute may tick over between the two reads; either side is correct.
    let a_minute_later = format(seconds + 60);
    let actual = now();
    assert!(
        actual == expected || actual == a_minute_later,
        "clock said {actual:?}, local time is {expected:?}"
    );
}

#[test]
fn real_clock_cache_reuses_formatted_string_within_epoch_second_and_refreshes_on_tick() {
    super::REAL_CACHE.with(|slot| *slot.borrow_mut() = None);
    let mut calls = 0usize;
    let first = cached_at(10, || {
        calls += 1;
        9 * 3600 + 7 * 60
    });
    let second = cached_at(10, || {
        calls += 1;
        10 * 3600
    });
    assert_eq!(first, " 9:07 AM");
    assert_eq!(second, " 9:07 AM");
    assert_eq!(calls, 1);

    let next_sec = cached_at(11, || {
        calls += 1;
        10 * 3600 + 8 * 60
    });
    assert_eq!(next_sec, "10:08 AM");
    assert_eq!(calls, 2);
    super::REAL_CACHE.with(|slot| *slot.borrow_mut() = None);

    super::set_test_time(Some(12 * 3600));
    assert_eq!(now(), "12:00 PM");
}

#[test]
fn local_month_day_returns_valid_calendar_date() {
    let (month, day) = super::local_month_day();
    assert!((1..=12).contains(&month), "month out of range: {month}");
    assert!((1..=31).contains(&day), "day out of range: {day}");
}
