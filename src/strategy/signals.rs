use crate::market::Edge;
use super::SignalType;

#[derive(Debug, Clone, Copy)]
pub struct TradeSignal {
    pub signal_type: SignalType,
    pub edge: Edge,
    pub confidence: f64,  // 0.0 to 1.0
}

impl TradeSignal {
    pub fn new(signal_type: SignalType, edge: Edge, confidence: f64) -> Self {
        Self {
            signal_type,
            edge,
            confidence,
        }
    }

    pub fn is_strong(&self) -> bool {
        self.confidence > 0.8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signal_creation() {
        let edge = Edge::new(100.5, 100.0, 1000);
        let signal = TradeSignal::new(SignalType::Entry, edge, 0.9);
        assert!(signal.is_strong());
    }
}
