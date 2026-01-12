use rust_decimal::Decimal;
use trading_core::Candle;

/// Calculate Average True Range (ATR) from candles
///
/// ATR measures market volatility by calculating the average of True Range values.
/// True Range = max(high - low, |high - prev_close|, |low - prev_close|)
/// ATR = Simple Moving Average of True Range over a period (default 14)
///
/// **No Look-Ahead Guarantee**: Only uses candles with timestamp < current_timestamp
pub struct ATR {
    period: usize,
}

impl ATR {
    pub fn new(period: usize) -> Self {
        Self { period }
    }

    pub fn default() -> Self {
        Self::new(14)
    }

    /// Calculate ATR from a sequence of candles
    ///
    /// # Arguments
    /// * `candles` - Sorted candles (oldest first), must have at least `period + 1` candles
    ///
    /// # Returns
    /// ATR value, or None if insufficient data
    pub fn calculate(&self, candles: &[Candle]) -> Option<Decimal> {
        if candles.len() < self.period + 1 {
            return None;
        }

        // Calculate True Range for each candle (starting from index 1, need prev_close)
        let mut true_ranges = Vec::new();

        for i in 1..candles.len() {
            let current = &candles[i];
            let prev = &candles[i - 1];

            let tr = self.true_range(current, prev.close);
            true_ranges.push(tr);
        }

        // Need at least `period` true ranges
        if true_ranges.len() < self.period {
            return None;
        }

        // Calculate ATR as SMA of last `period` true ranges
        let atr_sum: Decimal = true_ranges.iter().rev().take(self.period).sum();

        Some(atr_sum / Decimal::from(self.period))
    }

    /// Calculate True Range for a single candle
    ///
    /// TR = max(high - low, |high - prev_close|, |low - prev_close|)
    fn true_range(&self, candle: &Candle, prev_close: Decimal) -> Decimal {
        let hl = candle.high - candle.low;
        let hc = (candle.high - prev_close).abs();
        let lc = (candle.low - prev_close).abs();

        hl.max(hc).max(lc)
    }

    /// Calculate ATR using only candles before a given timestamp (no look-ahead)
    ///
    /// # Arguments
    /// * `candles` - All available candles (sorted, oldest first)
    /// * `current_timestamp` - Current timestamp (exclusive - only use candles before this)
    ///
    /// # Returns
    /// ATR value, or None if insufficient data
    pub fn calculate_no_lookahead(
        &self,
        candles: &[Candle],
        current_timestamp: chrono::DateTime<chrono::Utc>,
    ) -> Option<Decimal> {
        // Filter to only candles before current timestamp
        let prior_candles: Vec<&Candle> = candles
            .iter()
            .filter(|c| c.timestamp < current_timestamp)
            .collect();

        if prior_candles.len() < self.period + 1 {
            return None;
        }

        // Convert to owned Vec for calculate()
        let owned_candles: Vec<Candle> = prior_candles.iter().map(|c| (*c).clone()).collect();
        self.calculate(&owned_candles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use rust_decimal_macros::dec;
    use trading_core::Market;
    use trading_core::Symbol;

    fn create_candle(
        ts: chrono::DateTime<Utc>,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
    ) -> Candle {
        Candle::new(
            ts,
            dec!(open),
            dec!(high),
            dec!(low),
            dec!(close),
            dec!(1000000),
        )
    }

    #[test]
    fn test_atr_calculation() {
        let atr = ATR::new(3); // Use period 3 for easier testing
        let base_time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        // Create candles with known volatility
        // Day 1: 100-105 range
        let c1 = create_candle(
            base_time + chrono::Duration::days(1),
            100.0,
            105.0,
            99.0,
            104.0,
        );
        // Day 2: 104-110 range, gap up
        let c2 = create_candle(
            base_time + chrono::Duration::days(2),
            104.0,
            110.0,
            103.0,
            109.0,
        );
        // Day 3: 109-112 range
        let c3 = create_candle(
            base_time + chrono::Duration::days(3),
            109.0,
            112.0,
            108.0,
            111.0,
        );
        // Day 4: 111-115 range
        let c4 = create_candle(
            base_time + chrono::Duration::days(4),
            111.0,
            115.0,
            110.0,
            114.0,
        );

        let candles = vec![c1, c2, c3, c4];

        // Calculate ATR from all candles
        let result = atr.calculate(&candles);
        assert!(
            result.is_some(),
            "ATR should be calculable with 4 candles (period 3)"
        );

        let atr_value = result.unwrap();
        assert!(atr_value > dec!(0), "ATR should be positive");
    }

    #[test]
    fn test_atr_insufficient_data() {
        let atr = ATR::new(14);
        let base_time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        // Only 5 candles, need 15 for period 14
        let candles: Vec<Candle> = (1..=5)
            .map(|i| {
                create_candle(
                    base_time + chrono::Duration::days(i),
                    100.0 + i as f64,
                    105.0 + i as f64,
                    99.0 + i as f64,
                    104.0 + i as f64,
                )
            })
            .collect();

        let result = atr.calculate(&candles);
        assert!(
            result.is_none(),
            "ATR should return None with insufficient data"
        );
    }

    #[test]
    fn test_atr_no_lookahead() {
        let atr = ATR::new(3);
        let base_time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        // Create candles including future ones
        let c1 = create_candle(
            base_time + chrono::Duration::days(1),
            100.0,
            105.0,
            99.0,
            104.0,
        );
        let c2 = create_candle(
            base_time + chrono::Duration::days(2),
            104.0,
            110.0,
            103.0,
            109.0,
        );
        let c3 = create_candle(
            base_time + chrono::Duration::days(3),
            109.0,
            112.0,
            108.0,
            111.0,
        );
        let c4 = create_candle(
            base_time + chrono::Duration::days(4),
            111.0,
            115.0,
            110.0,
            114.0,
        );
        let c5 = create_candle(
            base_time + chrono::Duration::days(5),
            114.0,
            120.0,
            113.0,
            119.0,
        );

        let all_candles = vec![c1, c2, c3, c4, c5];

        // Calculate ATR at day 4 (should not use day 5)
        let current_ts = base_time + chrono::Duration::days(4) + chrono::Duration::hours(12);
        let result = atr.calculate_no_lookahead(&all_candles, current_ts);

        assert!(
            result.is_some(),
            "ATR should be calculable with prior candles"
        );

        // Calculate manually to verify
        let prior_candles: Vec<&Candle> = all_candles
            .iter()
            .filter(|c| c.timestamp < current_ts)
            .collect();

        assert_eq!(prior_candles.len(), 4, "Should have 4 prior candles");

        // Verify ATR only uses candles before current_ts
        let manual_atr = atr.calculate(
            &prior_candles
                .iter()
                .map(|c| (*c).clone())
                .collect::<Vec<_>>(),
        );
        assert_eq!(
            result, manual_atr,
            "No-lookahead ATR should match manual calculation"
        );
    }

    #[test]
    fn test_true_range_calculation() {
        let atr = ATR::new(14);
        let base_time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        // Test case: gap up
        // Prev close: 100
        // Current: high=110, low=105, close=108
        // TR should be max(110-105=5, |110-100|=10, |105-100|=5) = 10
        let candle = create_candle(base_time, 108.0, 110.0, 105.0, 108.0);
        let tr = atr.true_range(&candle, dec!(100));
        assert_eq!(tr, dec!(10), "True Range should be 10 for gap up scenario");

        // Test case: gap down
        // Prev close: 100
        // Current: high=95, low=90, close=92
        // TR should be max(95-90=5, |95-100|=5, |90-100|=10) = 10
        let candle = create_candle(base_time, 92.0, 95.0, 90.0, 92.0);
        let tr = atr.true_range(&candle, dec!(100));
        assert_eq!(
            tr,
            dec!(10),
            "True Range should be 10 for gap down scenario"
        );

        // Test case: normal range (no gap)
        // Prev close: 100
        // Current: high=105, low=98, close=103
        // TR should be max(105-98=7, |105-100|=5, |98-100|=2) = 7
        let candle = create_candle(base_time, 100.0, 105.0, 98.0, 103.0);
        let tr = atr.true_range(&candle, dec!(100));
        assert_eq!(tr, dec!(7), "True Range should be 7 for normal range");
    }
}
