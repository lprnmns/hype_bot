pub mod arbitrage;
pub mod signals;

pub use arbitrage::ArbitrageEngine;
pub use signals::TradeSignal;

use crate::market::Edge;

#[derive(Debug, Clone, Copy)]
pub enum SignalType {
    Entry,
    Exit,
    None,
}

impl SignalType {
    pub fn is_tradeable(&self) -> bool {
        !matches!(self, SignalType::None)
    }
}
