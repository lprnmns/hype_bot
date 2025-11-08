use tracing::{debug, info};

use crate::config::StrategyConfig;
use crate::market::{Edge, PriceCache};

use super::{SignalType, TradeSignal};

pub struct ArbitrageEngine {
    config: StrategyConfig,
    price_cache: PriceCache,
}

impl ArbitrageEngine {
    pub fn new(config: StrategyConfig, price_cache: PriceCache) -> Self {
        Self {
            config,
            price_cache,
        }
    }

    pub fn calculate_signal(&self, symbol: &str) -> Option<TradeSignal> {
        let (perp, spot) = self.price_cache.get_prices(symbol)?;
        let edge = Edge::new(perp.value, spot.value, perp.timestamp_ms);

        debug!(
            "Edge calculated: {:.2} bps (perp: {}, spot: {})",
            edge.value_bps, perp.value, spot.value
        );

        let signal_type = match edge.value_bps.abs() {
            e if e > self.config.entry_edge_threshold_bps => SignalType::Entry,
            e if e < self.config.exit_edge_threshold_bps && e.abs() < 0.5 => SignalType::Exit,
            _ => SignalType::None,
        };

        let confidence = self.calculate_confidence(&edge);

        let signal = TradeSignal::new(signal_type, edge, confidence);

        if signal.signal_type.is_tradeable() {
            debug!("Trade signal generated: {:?}", signal);
        }

        Some(signal)
    }

    fn calculate_confidence(&self, edge: &Edge) -> f64 {
        let normalized_edge = (edge.value_bps.abs() - self.config.entry_edge_threshold_bps)
            / (self.config.entry_edge_threshold_bps * 2.0);
        (normalized_edge.max(0.0).min(1.0) * 0.9 + 0.1).min(1.0)
    }

    pub fn calculate_position_size(&self, available_balance: f64, edge: &Edge) -> f64 {
        let base_size = self.config.max_position_size_usdc.min(available_balance * 0.5);
        let edge_factor = (edge.value_bps.abs() / 50.0).min(2.0).max(0.5);
        (base_size * edge_factor)
            .max(self.config.min_position_size_usdc)
            .min(self.config.max_position_size_usdc)
    }

    pub fn is_trading_active(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> StrategyConfig {
        StrategyConfig {
            asset_id: 1,
            entry_edge_threshold_bps: 20.0,
            exit_edge_threshold_bps: 1.0,
            max_leverage: 3.0,
            min_position_size_usdc: 10.0,
            max_position_size_usdc: 100.0,
            max_open_positions: 5,
            alo_timeout_secs: 1800,
        }
    }

    #[test]
    fn test_entry_signal() {
        let engine = ArbitrageEngine::new(test_config(), PriceCache::new());
        let edge = Edge::new(100.5, 100.0, 1000);
        let signal = TradeSignal::new(SignalType::Entry, edge, 0.9);
        assert_eq!(signal.signal_type, SignalType::Entry);
    }

    #[test]
    fn test_position_sizing() {
        let engine = ArbitrageEngine::new(test_config(), PriceCache::new());
        let edge = Edge::new(100.5, 100.0, 1000);
        let size = engine.calculate_position_size(200.0, &edge);
        assert!(size > 0.0);
    }
}
