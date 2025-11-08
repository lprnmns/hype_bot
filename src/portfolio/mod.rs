pub mod position;
pub mod pnl;

pub use position::{Position, PositionState};
pub use pnl::PnLCalculator;

use dashmap::DashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Portfolio {
    positions: Arc<DashMap<String, Position>>,
    total_balance: Arc<parking_lot::Mutex<f64>>,
}

impl Portfolio {
    pub fn new(initial_balance: f64) -> Self {
        Self {
            positions: Arc::new(DashMap::new()),
            total_balance: Arc::new(parking_lot::Mutex::new(initial_balance)),
        }
    }

    pub fn add_position(&self, id: String, position: Position) {
        self.positions.insert(id, position);
    }

    pub fn get_position(&self, id: &str) -> Option<Position> {
        self.positions.get(id).map(|r| r.clone())
    }

    pub fn update_balance(&self, new_balance: f64) {
        *self.total_balance.lock() = new_balance;
    }

    pub fn get_balance(&self) -> f64 {
        *self.total_balance.lock()
    }

    pub fn open_positions_count(&self) -> usize {
        self.positions.iter().filter(|p| p.is_open()).count()
    }

    pub fn total_unrealized_pnl(&self) -> f64 {
        self.positions
            .iter()
            .map(|p| p.unrealized_pnl())
            .sum()
    }
}

impl Default for Portfolio {
    fn default() -> Self {
        Self::new(0.0)
    }
}
