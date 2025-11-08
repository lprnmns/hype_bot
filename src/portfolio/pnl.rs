use super::Position;

pub struct PnLCalculator;

impl PnLCalculator {
    pub fn calculate_total_pnl(positions: &[Position]) -> f64 {
        positions.iter().map(|p| p.realized_pnl()).sum()
    }

    pub fn calculate_win_rate(positions: &[Position]) -> f64 {
        if positions.is_empty() {
            return 0.0;
        }

        let winning = positions.iter().filter(|p| p.realized_pnl() > 0.0).count();
        (winning as f64) / (positions.len() as f64)
    }

    pub fn calculate_avg_trade_duration(positions: &[Position]) -> u64 {
        if positions.is_empty() {
            return 0;
        }

        let total_duration: u64 = positions.iter().map(|p| p.duration_ms()).sum();
        total_duration / positions.len() as u64
    }

    pub fn calculate_roi(initial_balance: f64, total_pnl: f64) -> f64 {
        if initial_balance == 0.0 {
            return 0.0;
        }
        (total_pnl / initial_balance) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pnl_calculation() {
        let mut pos1 = Position::new("p1".to_string(), 1, 100.0, 10.0, 5.0, 2.0);
        pos1.close(105.0);

        let total_pnl = PnLCalculator::calculate_total_pnl(&[pos1]);
        assert!(total_pnl > 0.0);
    }

    #[test]
    fn test_win_rate() {
        let mut pos1 = Position::new("p1".to_string(), 1, 100.0, 10.0, 5.0, 2.0);
        pos1.close(105.0);

        let mut pos2 = Position::new("p2".to_string(), 1, 100.0, 10.0, 5.0, 2.0);
        pos2.close(95.0);

        let rate = PnLCalculator::calculate_win_rate(&[pos1, pos2]);
        assert_eq!(rate, 0.5);
    }
}
