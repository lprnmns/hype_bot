use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PositionState {
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "closing")]
    Closing,
    #[serde(rename = "closed")]
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub id: String,
    pub asset: u32,
    pub entry_price: f64,
    pub size: f64,
    pub perp_size: f64,
    pub spot_size: f64,
    pub leverage: f64,
    pub entry_time: u64,
    pub exit_time: Option<u64>,
    pub exit_price: Option<f64>,
    pub state: PositionState,
}

impl Position {
    pub fn new(
        id: String,
        asset: u32,
        entry_price: f64,
        size: f64,
        perp_size: f64,
        leverage: f64,
    ) -> Self {
        let entry_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        Self {
            id,
            asset,
            entry_price,
            size,
            perp_size,
            spot_size: size - perp_size,
            leverage,
            entry_time,
            exit_time: None,
            exit_price: None,
            state: PositionState::Open,
        }
    }

    pub fn is_open(&self) -> bool {
        self.state == PositionState::Open
    }

    pub fn close(&mut self, exit_price: f64) {
        self.exit_price = Some(exit_price);
        self.exit_time = Some(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
        );
        self.state = PositionState::Closed;
    }

    pub fn unrealized_pnl(&self) -> f64 {
        if !self.is_open() {
            return self.realized_pnl();
        }
        0.0  // Would need current price
    }

    pub fn realized_pnl(&self) -> f64 {
        if let Some(exit_price) = self.exit_price {
            let price_diff = exit_price - self.entry_price;
            price_diff * self.size / self.entry_price
        } else {
            0.0
        }
    }

    pub fn duration_ms(&self) -> u64 {
        let end_time = self.exit_time.unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64
        });
        end_time - self.entry_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_creation() {
        let pos = Position::new("pos1".to_string(), 1, 100.0, 10.0, 5.0, 2.0);
        assert_eq!(pos.is_open(), true);
        assert_eq!(pos.spot_size, 5.0);
    }

    #[test]
    fn test_position_close() {
        let mut pos = Position::new("pos1".to_string(), 1, 100.0, 10.0, 5.0, 2.0);
        pos.close(105.0);
        assert_eq!(pos.state, PositionState::Closed);
        assert!(pos.realized_pnl() > 0.0);
    }
}
