use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone)]
pub struct Metrics {
    messages_in: Arc<AtomicU64>,
    messages_out: Arc<AtomicU64>,
    subscriptions: Arc<AtomicUsize>,
    start_time: Arc<Instant>,
    bytes_in: Arc<AtomicU64>,
    bytes_out: Arc<AtomicU64>,
    topic_counts: Arc<std::sync::Mutex<HashMap<String, u64>>>,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            messages_in: Arc::new(AtomicU64::new(0)),
            messages_out: Arc::new(AtomicU64::new(0)),
            subscriptions: Arc::new(AtomicUsize::new(0)),
            start_time: Arc::new(Instant::now()),
            bytes_in: Arc::new(AtomicU64::new(0)),
            bytes_out: Arc::new(AtomicU64::new(0)),
            topic_counts: Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }

    pub fn record_message_in(&self, topic: &str, size: usize) {
        self.messages_in.fetch_add(1, Ordering::Relaxed);
        self.bytes_in.fetch_add(size as u64, Ordering::Relaxed);
        if let Ok(mut counts) = self.topic_counts.lock() {
            *counts.entry(topic.to_string()).or_insert(0) += 1;
        }
    }

    pub fn record_message_out(&self, size: usize) {
        self.messages_out.fetch_add(1, Ordering::Relaxed);
        self.bytes_out.fetch_add(size as u64, Ordering::Relaxed);
    }

    pub fn record_subscription(&self, active: bool) {
        if active {
            self.subscriptions.fetch_add(1, Ordering::Relaxed);
        } else {
            self.subscriptions.fetch_sub(1, Ordering::Relaxed);
        }
    }

    pub fn messages_in(&self) -> u64 {
        self.messages_in.load(Ordering::Relaxed)
    }

    pub fn messages_out(&self) -> u64 {
        self.messages_out.load(Ordering::Relaxed)
    }

    pub fn subscriptions(&self) -> usize {
        self.subscriptions.load(Ordering::Relaxed)
    }

    pub fn bytes_in(&self) -> u64 {
        self.bytes_in.load(Ordering::Relaxed)
    }

    pub fn bytes_out(&self) -> u64 {
        self.bytes_out.load(Ordering::Relaxed)
    }

    pub fn uptime_secs(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }

    pub fn messages_per_sec(&self) -> f64 {
        let secs = self.uptime_secs();
        if secs == 0 {
            return 0.0;
        }
        self.messages_out() as f64 / secs as f64
    }

    pub fn topic_summary(&self) -> HashMap<String, u64> {
        self.topic_counts.lock().unwrap().clone()
    }

    pub fn report(&self) -> String {
        format!(
            "Proxy2 Metrics:\n  Uptime: {}s\n  Messages In: {}\n  Messages Out: {}\n  Subscriptions: {}\n  Bytes In: {}\n  Bytes Out: {}\n  Msg/sec: {:.2}",
            self.uptime_secs(),
            self.messages_in(),
            self.messages_out(),
            self.subscriptions(),
            self.bytes_in(),
            self.bytes_out(),
            self.messages_per_sec()
        )
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_initial_state() {
        let metrics = Metrics::new();
        assert_eq!(metrics.messages_in(), 0);
        assert_eq!(metrics.messages_out(), 0);
        assert_eq!(metrics.subscriptions(), 0);
        assert_eq!(metrics.bytes_in(), 0);
        assert_eq!(metrics.bytes_out(), 0);
    }

    #[test]
    fn test_record_message_in() {
        let metrics = Metrics::new();
        metrics.record_message_in("service.feature.snapshot.AAPL", 100);
        assert_eq!(metrics.messages_in(), 1);
        assert_eq!(metrics.bytes_in(), 100);
    }

    #[test]
    fn test_record_message_out() {
        let metrics = Metrics::new();
        metrics.record_message_out(200);
        assert_eq!(metrics.messages_out(), 1);
        assert_eq!(metrics.bytes_out(), 200);
    }

    #[test]
    fn test_record_subscription() {
        let metrics = Metrics::new();
        metrics.record_subscription(true);
        metrics.record_subscription(true);
        assert_eq!(metrics.subscriptions(), 2);
        metrics.record_subscription(false);
        assert_eq!(metrics.subscriptions(), 1);
    }

    #[test]
    fn test_messages_per_sec() {
        let metrics = Metrics::new();
        metrics.record_message_out(100);
        metrics.record_message_out(100);
        let mps = metrics.messages_per_sec();
        assert!(mps >= 0.0);
    }

    #[test]
    fn test_topic_summary() {
        let metrics = Metrics::new();
        metrics.record_message_in("service.feature.snapshot.AAPL", 100);
        metrics.record_message_in("service.feature.snapshot.AAPL", 100);
        metrics.record_message_in("service.model.inference.TSLA", 50);
        let summary = metrics.topic_summary();
        assert_eq!(summary.get("service.feature.snapshot.AAPL"), Some(&2));
        assert_eq!(summary.get("service.model.inference.TSLA"), Some(&1));
    }

    #[test]
    fn test_report_format() {
        let metrics = Metrics::new();
        let report = metrics.report();
        assert!(report.contains("Proxy2 Metrics:"));
        assert!(report.contains("Uptime:"));
        assert!(report.contains("Messages In:"));
        assert!(report.contains("Messages Out:"));
    }
}
