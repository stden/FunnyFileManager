//! Purpose: Atomic in-process counters and in-flight tracking for `/health`
//! and structured audit logging.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

#[cfg(test)]
mod tests;

/// Outcome of a single completed MCP tool invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallOutcome {
    Ok,
    Error,
}

impl CallOutcome {
    #[must_use]
    pub const fn is_ok(self) -> bool {
        matches!(self, Self::Ok)
    }
}

/// Point-in-time metrics snapshot returned for `/health` serialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricsSnapshot {
    pub uptime_secs: u64,
    pub in_flight: usize,
    pub tool_calls_total: u64,
    pub tool_errors_total: u64,
    pub rate_limited_total: u64,
    pub rejected_connections: u64,
}

/// Lock-free atomic metrics shared across the MCP server and HTTP transport.
#[derive(Debug)]
pub struct ServerMetrics {
    started_at: Instant,
    tool_calls_total: AtomicU64,
    tool_errors_total: AtomicU64,
    in_flight: AtomicUsize,
    rate_limited_total: AtomicU64,
    rejected_connections: AtomicU64,
}

impl Default for ServerMetrics {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerMetrics {
    #[must_use]
    pub fn new() -> Self {
        Self {
            started_at: Instant::now(),
            tool_calls_total: AtomicU64::new(0),
            tool_errors_total: AtomicU64::new(0),
            in_flight: AtomicUsize::new(0),
            rate_limited_total: AtomicU64::new(0),
            rejected_connections: AtomicU64::new(0),
        }
    }

    /// Increment `in_flight` and return an RAII guard that decrements on drop.
    #[must_use]
    pub fn enter_call(&self) -> InFlightGuard<'_> {
        self.in_flight.fetch_add(1, Ordering::Relaxed);
        InFlightGuard { metrics: self }
    }

    /// Record a completed tool invocation (`CallOutcome::Error` also increments errors).
    pub fn record_outcome(&self, outcome: CallOutcome) {
        self.tool_calls_total.fetch_add(1, Ordering::Relaxed);
        match outcome {
            CallOutcome::Ok => {}
            CallOutcome::Error => {
                self.tool_errors_total.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Record a request blocked by the HTTP Bearer auth rate limiter.
    pub fn record_rate_limited(&self) {
        self.rate_limited_total.fetch_add(1, Ordering::Relaxed);
    }

    /// Record a connection dropped because `max_connections` was saturated.
    pub fn record_rejected_connection(&self) {
        self.rejected_connections.fetch_add(1, Ordering::Relaxed);
    }

    /// Read a point-in-time snapshot of all server metrics.
    #[must_use]
    pub fn snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            uptime_secs: self.started_at.elapsed().as_secs(),
            in_flight: self.in_flight.load(Ordering::Relaxed),
            tool_calls_total: self.tool_calls_total.load(Ordering::Relaxed),
            tool_errors_total: self.tool_errors_total.load(Ordering::Relaxed),
            rate_limited_total: self.rate_limited_total.load(Ordering::Relaxed),
            rejected_connections: self.rejected_connections.load(Ordering::Relaxed),
        }
    }
}

/// Decrements [`ServerMetrics`]'s `in_flight` counter even when a future is cancelled.
pub struct InFlightGuard<'a> {
    metrics: &'a ServerMetrics,
}

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        self.metrics.in_flight.fetch_sub(1, Ordering::Relaxed);
    }
}
