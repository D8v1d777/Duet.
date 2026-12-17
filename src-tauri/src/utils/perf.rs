//! Performance metrics and sampling profiler.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Simple metrics collector.
pub struct Metrics {
    pub lines_parsed: AtomicU64,
    pub lines_indexed: AtomicU64,
    pub bytes_read: AtomicU64,
    pub parse_errors: AtomicU64,
    pub index_errors: AtomicU64,
    pub tail_latency_sum: AtomicU64, // nanoseconds
    pub tail_latency_count: AtomicU64,
    pub search_latency_sum: AtomicU64, // nanoseconds
    pub search_latency_count: AtomicU64,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            lines_parsed: AtomicU64::new(0),
            lines_indexed: AtomicU64::new(0),
            bytes_read: AtomicU64::new(0),
            parse_errors: AtomicU64::new(0),
            index_errors: AtomicU64::new(0),
            tail_latency_sum: AtomicU64::new(0),
            tail_latency_count: AtomicU64::new(0),
            search_latency_sum: AtomicU64::new(0),
            search_latency_count: AtomicU64::new(0),
        }
    }

    pub fn increment_parsed(&self, count: u64) {
        self.lines_parsed.fetch_add(count, Ordering::Relaxed);
    }

    pub fn increment_indexed(&self, count: u64) {
        self.lines_indexed.fetch_add(count, Ordering::Relaxed);
    }

    pub fn increment_bytes(&self, bytes: u64) {
        self.bytes_read.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn increment_parse_errors(&self) {
        self.parse_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_index_errors(&self) {
        self.index_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_tail_latency(&self, duration: Duration) {
        self.tail_latency_sum.fetch_add(duration.as_nanos() as u64, Ordering::Relaxed);
        self.tail_latency_count.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_search_latency(&self, duration: Duration) {
        self.search_latency_sum.fetch_add(duration.as_nanos() as u64, Ordering::Relaxed);
        self.search_latency_count.fetch_add(1, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            lines_parsed: self.lines_parsed.load(Ordering::Relaxed),
            lines_indexed: self.lines_indexed.load(Ordering::Relaxed),
            bytes_read: self.bytes_read.load(Ordering::Relaxed),
            parse_errors: self.parse_errors.load(Ordering::Relaxed),
            index_errors: self.index_errors.load(Ordering::Relaxed),
            avg_tail_latency_ms: self.avg_tail_latency_ms(),
            avg_search_latency_ms: self.avg_search_latency_ms(),
        }
    }

    fn avg_tail_latency_ms(&self) -> f64 {
        let count = self.tail_latency_count.load(Ordering::Relaxed);
        if count == 0 {
            0.0
        } else {
            self.tail_latency_sum.load(Ordering::Relaxed) as f64 / count as f64 / 1_000_000.0
        }
    }

    fn avg_search_latency_ms(&self) -> f64 {
        let count = self.search_latency_count.load(Ordering::Relaxed);
        if count == 0 {
            0.0
        } else {
            self.search_latency_sum.load(Ordering::Relaxed) as f64 / count as f64 / 1_000_000.0
        }
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Snapshot of metrics for reporting.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MetricsSnapshot {
    pub lines_parsed: u64,
    pub lines_indexed: u64,
    pub bytes_read: u64,
    pub parse_errors: u64,
    pub index_errors: u64,
    pub avg_tail_latency_ms: f64,
    pub avg_search_latency_ms: f64,
}

/// Timer for measuring operation duration.
pub struct Timer {
    start: Instant,
}

impl Timer {
    pub fn start() -> Self {
        Self { start: Instant::now() }
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    pub fn elapsed_ms(&self) -> f64 {
        self.elapsed().as_secs_f64() * 1000.0
    }
}

/// Global metrics instance (lazy initialized).
static GLOBAL_METRICS: once_cell::sync::Lazy<Arc<Metrics>> = once_cell::sync::Lazy::new(|| Arc::new(Metrics::new()));

pub fn global_metrics() -> Arc<Metrics> {
    GLOBAL_METRICS.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timer() {
        let timer = Timer::start();
        std::thread::sleep(Duration::from_millis(10));
        assert!(timer.elapsed_ms() >= 10.0);
    }

    #[test]
    fn test_metrics() {
        let metrics = Metrics::new();
        metrics.increment_parsed(100);
        metrics.increment_indexed(50);
        metrics.record_tail_latency(Duration::from_millis(5));
        metrics.record_tail_latency(Duration::from_millis(15));

        let snap = metrics.snapshot();
        assert_eq!(snap.lines_parsed, 100);
        assert_eq!(snap.lines_indexed, 50);
        assert!((snap.avg_tail_latency_ms - 10.0).abs() < 0.1);
    }
}