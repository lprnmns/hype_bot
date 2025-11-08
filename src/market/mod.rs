pub mod price_cache;
pub mod websocket;

pub use price_cache::PriceCache;
pub use websocket::MarketFeed;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Price {
    pub value: f64,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct Edge {
    pub value_bps: f64,  // Edge in basis points
    pub perp_price: f64,
    pub spot_price: f64,
    pub timestamp_ms: u64,
}

impl Edge {
    pub fn new(perp_price: f64, spot_price: f64, timestamp_ms: u64) -> Self {
        let value_bps = ((perp_price - spot_price) / spot_price) * 10000.0;
        Self {
            value_bps,
            perp_price,
            spot_price,
            timestamp_ms,
        }
    }

    pub fn is_tradeable(&self, min_edge_bps: f64) -> bool {
        self.value_bps.abs() > min_edge_bps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edge_calculation() {
        let edge = Edge::new(100.0, 99.0, 1000);
        assert!((edge.value_bps - 100.91).abs() < 0.1);
    }

    #[test]
    fn test_edge_tradeable() {
        let edge = Edge::new(100.5, 100.0, 1000);
        assert!(edge.is_tradeable(20.0));
    }
}
