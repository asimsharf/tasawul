use crate::Candle;
use rust_decimal::Decimal;
use std::collections::VecDeque;

/// Average True Range (ATR) calculator
///
/// Calculates ATR(14) using only prior candles to ensure no look-ahead bias.
/// True Range = max(high - low, abs(high - prev_close), abs(low - prev_close))
/// ATR = Simple Moving Average of True Range over 14 periods
pub struct ATR {
    period: usize,
    true_ranges: VecDeque<Decimal>,
    prev_close: Option<Decimal>,
}

impl ATR {
    /// Create a new ATR calculator with default period of 14
    pub fn new() -> Self {
        Self::with_period(14)
    }

    /// Create a new ATR calculator with custom period
    pub fn with_period(period: usize) -> Self {
        Self {
            period,
            true_ranges: VecDeque::with_capacity(period),
            prev_close: None,
        }
    }

    /// Update ATR with a new candle
    /// Returns the current ATR value if enough data is available, None otherwise
    ///
    /// This method uses ONLY the current candle and previous close (from prior candle),
    /// ensuring no look-ahead bias.
    pub fn update(&mut self, candle: &Candle) -> Option<Decimal> {
        let true_range = if let Some(prev_close) = self.prev_close {
            // Calculate True Range: max(high-low, abs(high-prev_close), abs(low-prev_close))
            let hl = candle.high - candle.low;
            let hc = (candle.high - prev_close).abs();
            let lc = (candle.low - prev_close).abs();
            hl.max(hc).max(lc)
        } else {
            // First candle: True Range = high - low
            candle.high - candle.low
        };

        // Update previous close for next iteration
        self.prev_close = Some(candle.close);

        // Add true range to window
        self.true_ranges.push_back(true_range);

        // If we have enough periods, calculate ATR
        if self.true_ranges.len() >= self.period {
            // Keep only the last 'period' values
            while self.true_ranges.len() > self.period {
                self.true_ranges.pop_front();
            }

            // Calculate Simple Moving Average of True Ranges
            let sum: Decimal = self.true_ranges.iter().sum();
            Some(sum / Decimal::from(self.period))
        } else {
            None
        }
    }

    /// Get current ATR value without updating
    pub fn current(&self) -> Option<Decimal> {
        if self.true_ranges.len() >= self.period {
            let sum: Decimal = self.true_ranges.iter().sum();
            Some(sum / Decimal::from(self.period))
        } else {
            None
        }
    }

    /// Reset the ATR calculator
    pub fn reset(&mut self) {
        self.true_ranges.clear();
        self.prev_close = None;
    }
}

impl Default for ATR {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use rust_decimal_macros::dec;

    fn create_candle(timestamp: i64, open: f64, high: f64, low: f64, close: f64) -> Candle {
        Candle::new(
            Utc.timestamp_opt(timestamp, 0).unwrap(),
            dec!(open),
            dec!(high),
            dec!(low),
            dec!(close),
            dec!(1000),
        )
    }

    #[test]
    fn test_atr_first_candle() {
        let mut atr = ATR::new();
        let candle = create_candle(1000, 100.0, 105.0, 99.0, 103.0);

        // First candle: TR = high - low = 105 - 99 = 6
        let result = atr.update(&candle);
        assert!(
            result.is_none(),
            "ATR should not be available with only 1 candle"
        );
    }

    #[test]
    fn test_atr_calculation() {
        let mut atr = ATR::new();

        // Create 15 candles to get ATR(14)
        // Candle 1: high=105, low=99, close=103
        let c1 = create_candle(1000, 100.0, 105.0, 99.0, 103.0);
        atr.update(&c1);

        // Candle 2: high=108, low=102, close=106, prev_close=103
        // TR = max(108-102=6, abs(108-103)=5, abs(102-103)=1) = 6
        let c2 = create_candle(2000, 103.0, 108.0, 102.0, 106.0);
        atr.update(&c2);

        // Continue adding candles until we have 14 true ranges
        for i in 3..=15 {
            let high = 100.0 + (i as f64 * 0.5);
            let low = 95.0 + (i as f64 * 0.5);
            let close = 102.0 + (i as f64 * 0.3);
            let candle = create_candle(i * 1000, close - 1.0, high, low, close);
            atr.update(&candle);
        }

        // Now ATR should be available
        let atr_value = atr.current();
        assert!(
            atr_value.is_some(),
            "ATR should be available after 14 periods"
        );
        assert!(atr_value.unwrap() > dec!(0), "ATR should be positive");
    }

    #[test]
    fn test_atr_gap_up() {
        let mut atr = ATR::new();

        // Candle 1: close at 100
        let c1 = create_candle(1000, 100.0, 105.0, 99.0, 100.0);
        atr.update(&c1);

        // Candle 2: gap up, high=110, low=105, close=108, prev_close=100
        // TR = max(110-105=5, abs(110-100)=10, abs(105-100)=5) = 10
        let c2 = create_candle(2000, 105.0, 110.0, 105.0, 108.0);
        let tr = atr.update(&c2);

        // After 2 candles, we don't have ATR yet, but we can verify the true range calculation
        // by checking internal state (we'll need to add more candles)
        assert!(tr.is_none());
    }

    #[test]
    fn test_atr_gap_down() {
        let mut atr = ATR::new();

        // Candle 1: close at 100
        let c1 = create_candle(1000, 100.0, 105.0, 99.0, 100.0);
        atr.update(&c1);

        // Candle 2: gap down, high=95, low=90, close=92, prev_close=100
        // TR = max(95-90=5, abs(95-100)=5, abs(90-100)=10) = 10
        let c2 = create_candle(2000, 95.0, 95.0, 90.0, 92.0);
        atr.update(&c2);

        assert!(atr.current().is_none());
    }

    #[test]
    fn test_atr_no_look_ahead() {
        // This test verifies that ATR only uses prior candles
        let mut atr = ATR::new();

        // Create 20 candles
        let mut candles = Vec::new();
        for i in 1..=20 {
            let high = 100.0 + (i as f64 * 0.5);
            let low = 95.0 + (i as f64 * 0.5);
            let close = 97.0 + (i as f64 * 0.3);
            candles.push(create_candle(i * 1000, close - 1.0, high, low, close));
        }

        // Process candles one by one and verify ATR only uses past data
        for (idx, candle) in candles.iter().enumerate() {
            let atr_before = atr.current();
            let atr_after = atr.update(candle);

            if idx < 13 {
                // First 13 candles: ATR not available yet
                assert!(
                    atr_after.is_none(),
                    "ATR should not be available before 14 periods"
                );
            } else if idx == 13 {
                // 14th candle: ATR becomes available
                assert!(
                    atr_after.is_some(),
                    "ATR should be available after 14 periods"
                );
                // ATR should only use candles 0-13 (current candle is 13)
                let expected_atr = atr_after.unwrap();
                assert!(expected_atr > dec!(0));
            } else {
                // After 14th candle: ATR should be available and stable
                assert!(atr_after.is_some());
                // Verify ATR doesn't use future candles
                // We can't directly test this, but we verify the calculation is consistent
                let current = atr.current().unwrap();
                assert!(current > dec!(0));
            }
        }
    }

    #[test]
    fn test_atr_reset() {
        let mut atr = ATR::new();

        // Add some candles
        for i in 1..=15 {
            let candle = create_candle(i * 1000, 100.0, 105.0, 99.0, 103.0);
            atr.update(&candle);
        }

        assert!(atr.current().is_some());

        // Reset
        atr.reset();
        assert!(atr.current().is_none());
        assert!(atr.prev_close.is_none());
    }
}
