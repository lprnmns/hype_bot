use dashmap::DashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use super::Price;

#[derive(Clone)]
pub struct PriceCache {
    perp_prices: Arc<DashMap<String, Price>>,
    spot_prices: Arc<DashMap<String, Price>>,
    update_counter: Arc<AtomicU64>,
}

impl PriceCache {
    pub fn new() -> Self {
        Self {
            perp_prices: Arc::new(DashMap::new()),
            spot_prices: Arc::new(DashMap::new()),
            update_counter: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn update_perp_price(&self, symbol: impl Into<String>, price: Price) {
        let key = symbol.into();
        self.perp_prices.insert(key, price);
        self.update_counter.fetch_add(1, Ordering::Relaxed);
    }

    pub fn update_spot_price(&self, symbol: impl Into<String>, price: Price) {
        let key = symbol.into();
        self.spot_prices.insert(key, price);
        self.update_counter.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get_perp_price(&self, symbol: &str) -> Option<Price> {
        self.perp_prices.get(symbol).map(|r| *r)
    }

    pub fn get_spot_price(&self, symbol: &str) -> Option<Price> {
        self.spot_prices.get(symbol).map(|r| *r)
    }

    pub fn get_prices(&self, symbol: &str) -> Option<(Price, Price)> {
        let perp = self.get_perp_price(symbol)?;
        let spot = self.get_spot_price(symbol)?;
        Some((perp, spot))
    }

    pub fn update_count(&self) -> u64 {
        self.update_counter.load(Ordering::Relaxed)
    }

    pub fn clear(&self) {
        self.perp_prices.clear();
        self.spot_prices.clear();
    }
}

impl Default for PriceCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_cache_operations() {
        let cache = PriceCache::new();

        let price1 = Price {
            value: 100.0,
            timestamp_ms: 1000,
        };

        cache.update_perp_price("HYPE", price1);
        assert_eq!(cache.get_perp_price("HYPE").unwrap().value, 100.0);
        assert_eq!(cache.update_count(), 1);
    }

    #[test]
    fn test_concurrent_updates() {
        let cache = PriceCache::new();
        let cache_clone = cache.clone();

        std::thread::spawn(move || {
            for i in 0..100 {
                cache_clone.update_perp_price("HYPE", Price {
                    value: i as f64,
                    timestamp_ms: i as u64,
                });
            }
        });

        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(cache.update_count() > 0);
    }
}
