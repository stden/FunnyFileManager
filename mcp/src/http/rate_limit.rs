//! Purpose: Per-IP fixed-window failure tracker for HTTP Bearer authentication.

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

const WINDOW: Duration = Duration::from_secs(60);
const MAX_TRACKED_IPS: usize = 4096;

#[derive(Debug, Clone, Copy)]
struct FailureWindow {
    count: u32,
    window_start: Instant,
    blocked_until: Option<Instant>,
}

/// Bounded per-IP Bearer authentication failure tracker.
#[derive(Debug)]
pub struct AuthRateLimiter {
    limit_per_min: u32,
    entries: Mutex<BTreeMap<IpAddr, FailureWindow>>,
}

impl AuthRateLimiter {
    /// Create a rate limiter blocking an IP for 60s once it reaches `limit_per_min`
    /// consecutive failures (`0` disables rate limiting).
    #[must_use]
    pub fn new(limit_per_min: u32) -> Self {
        Self {
            limit_per_min,
            entries: Mutex::new(BTreeMap::new()),
        }
    }

    /// Return remaining `Retry-After` seconds if `ip` is currently blocked.
    #[must_use]
    pub fn check_blocked(&self, ip: IpAddr, now: Instant) -> Option<u64> {
        if self.limit_per_min == 0 {
            return None;
        }
        let guard = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let until = guard.get(&ip)?.blocked_until?;
        drop(guard);
        if until > now {
            Some(until.saturating_duration_since(now).as_secs().max(1))
        } else {
            None
        }
    }

    /// Record a failed Bearer attempt from `ip`, blocking once the window limit is hit.
    pub fn record_failure(&self, ip: IpAddr, now: Instant) {
        if self.limit_per_min == 0 {
            return;
        }
        let mut guard = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        prune_if_full(&mut guard, &ip, now);
        match guard.get_mut(&ip) {
            Some(entry) if now.saturating_duration_since(entry.window_start) < WINDOW => {
                entry.count = entry.count.saturating_add(1);
                if entry.count >= self.limit_per_min {
                    entry.blocked_until = Some(now + WINDOW);
                }
            }
            _ => {
                let blocked_until = (self.limit_per_min == 1).then_some(now + WINDOW);
                guard.insert(
                    ip,
                    FailureWindow {
                        count: 1,
                        window_start: now,
                        blocked_until,
                    },
                );
            }
        }
    }

    /// Clear tracked failures for `ip` after a valid Bearer authentication.
    pub fn record_success(&self, ip: IpAddr) {
        if self.limit_per_min == 0 {
            return;
        }
        let mut guard = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        guard.remove(&ip);
    }
}

fn prune_if_full(map: &mut BTreeMap<IpAddr, FailureWindow>, ip: &IpAddr, now: Instant) {
    if map.len() < MAX_TRACKED_IPS || map.contains_key(ip) {
        return;
    }
    map.retain(|_, window| {
        now.saturating_duration_since(window.window_start) < WINDOW
            || window.blocked_until.is_some_and(|until| until > now)
    });
    if map.len() >= MAX_TRACKED_IPS {
        let _ = map.pop_first();
    }
}
