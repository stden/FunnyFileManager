//! Purpose: Verify per-IP Bearer auth rate limiting, window resets, success reset, and map cap.

use super::*;
use std::net::Ipv4Addr;

#[test]
fn rate_limiter_blocks_after_limit_and_resets_on_window_or_success() {
    let ip: IpAddr = Ipv4Addr::LOCALHOST.into();
    let t0 = Instant::now();
    let limiter = AuthRateLimiter::new(3);

    assert_eq!(limiter.check_blocked(ip, t0), None);
    limiter.record_failure(ip, t0);
    limiter.record_failure(ip, t0 + Duration::from_secs(1));
    assert_eq!(limiter.check_blocked(ip, t0 + Duration::from_secs(2)), None);

    limiter.record_failure(ip, t0 + Duration::from_secs(2));
    assert!(limiter
        .check_blocked(ip, t0 + Duration::from_secs(3))
        .is_some());
    assert_eq!(
        limiter.check_blocked(ip, t0 + WINDOW + Duration::from_secs(3)),
        None
    );

    limiter.record_failure(ip, t0 + WINDOW + Duration::from_secs(4));
    limiter.record_success(ip);
    assert_eq!(
        limiter.check_blocked(ip, t0 + WINDOW + Duration::from_secs(5)),
        None
    );
}

#[test]
fn rate_limiter_disabled_mode_and_bounded_entry_map() {
    let ip: IpAddr = Ipv4Addr::LOCALHOST.into();
    let t0 = Instant::now();
    let disabled = AuthRateLimiter::new(0);
    disabled.record_failure(ip, t0);
    disabled.record_success(ip);
    assert_eq!(disabled.check_blocked(ip, t0), None);

    let single = AuthRateLimiter::new(1);
    for idx in 0..=(MAX_TRACKED_IPS + 2) {
        let addr = IpAddr::V4(Ipv4Addr::from(u32::try_from(idx).unwrap_or(0)));
        single.record_failure(addr, t0);
    }
    assert!(single.entries.lock().unwrap().len() <= MAX_TRACKED_IPS);
}

#[test]
fn prune_retains_active_blocks_after_window_and_drops_expired_entries() {
    let t0 = Instant::now();
    let limiter = AuthRateLimiter::new(2);
    let blocked_ip = IpAddr::V4(Ipv4Addr::from(0));
    limiter.record_failure(blocked_ip, t0);
    limiter.record_failure(blocked_ip, t0 + Duration::from_secs(40));
    for idx in 1..MAX_TRACKED_IPS {
        limiter.record_failure(
            IpAddr::V4(Ipv4Addr::from(u32::try_from(idx).unwrap_or(1))),
            t0,
        );
    }
    let fresh_ip = IpAddr::V4(Ipv4Addr::from(
        u32::try_from(MAX_TRACKED_IPS + 1).unwrap_or(2),
    ));
    let after = t0 + WINDOW + Duration::from_secs(10);
    limiter.record_failure(fresh_ip, after);
    assert!(limiter.check_blocked(blocked_ip, after).is_some());
    assert_eq!(limiter.entries.lock().unwrap().len(), 2);
}
