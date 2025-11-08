use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct BotMetrics {
    total_trades: Arc<AtomicU64>,
    successful_trades: Arc<AtomicU64>,
    rejected_orders: Arc<AtomicU64>,
    total_pnl_cents: Arc<AtomicU64>,  // Stored as i64 for atomicity
}

impl BotMetrics {
    pub fn new() -> Self {
        Self {
            total_trades: Arc::new(AtomicU64::new(0)),
            successful_trades: Arc::new(AtomicU64::new(0)),
            rejected_orders: Arc::new(AtomicU64::new(0)),
            total_pnl_cents: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn record_trade(&self, success: bool) {
        self.total_trades.fetch_add(1, Ordering::Relaxed);
        if success {
            self.successful_trades.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn record_rejection(&self) {
        self.rejected_orders.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get_total_trades(&self) -> u64 {
        self.total_trades.load(Ordering::Relaxed)
    }

    pub fn get_successful_trades(&self) -> u64 {
        self.successful_trades.load(Ordering::Relaxed)
    }

    pub fn get_rejected_orders(&self) -> u64 {
        self.rejected_orders.load(Ordering::Relaxed)
    }

    pub fn get_success_rate(&self) -> f64 {
        let total = self.get_total_trades();
        if total == 0 {
            return 0.0;
        }
        (self.get_successful_trades() as f64) / (total as f64)
    }

    pub fn get_rejection_rate(&self) -> f64 {
        let total = self.get_total_trades() + self.get_rejected_orders();
        if total == 0 {
            return 0.0;
        }
        (self.get_rejected_orders() as f64) / (total as f64)
    }
}

impl Default for BotMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_recording() {
        let metrics = BotMetrics::new();
        metrics.record_trade(true);
        metrics.record_trade(false);
        
        assert_eq!(metrics.get_total_trades(), 2);
        assert_eq!(metrics.get_successful_trades(), 1);
    }

    #[test]
    fn test_success_rate() {
        let metrics = BotMetrics::new();
        metrics.record_trade(true);
        metrics.record_trade(true);
        metrics.record_trade(false);
        
        assert!((metrics.get_success_rate() - 0.666).abs() < 0.01);
    }
}
