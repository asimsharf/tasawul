use chrono::{DateTime, Utc};
use std::collections::HashSet;
use trading_core::Candle;

#[derive(Debug, Clone)]
pub struct DataQualityCheck {
    pub missing_candles: Vec<DateTime<Utc>>,
    pub duplicates: Vec<DateTime<Utc>>,
    pub outliers: Vec<DateTime<Utc>>,
}

impl DataQualityCheck {
    pub fn check(candles: &[Candle], expected_interval_seconds: i64) -> Self {
        let mut missing = Vec::new();
        let mut duplicates = Vec::new();
        let mut outliers = Vec::new();
        let mut seen = HashSet::new();

        let mut sorted = candles.to_vec();
        sorted.sort_by_key(|c| c.timestamp);

        for (i, candle) in sorted.iter().enumerate() {
            // Check duplicates
            if !seen.insert(candle.timestamp) {
                duplicates.push(candle.timestamp);
            }

            // Check outliers (price anomalies)
            if !candle.validate() {
                outliers.push(candle.timestamp);
            }

            // Check for missing candles (gaps)
            if i > 0 {
                let prev = &sorted[i - 1];
                let gap = (candle.timestamp - prev.timestamp).num_seconds();
                if gap > expected_interval_seconds * 2 {
                    // More than double the expected interval suggests missing data
                    let mut current = prev.timestamp;
                    while (candle.timestamp - current).num_seconds() > expected_interval_seconds {
                        current = current + chrono::Duration::seconds(expected_interval_seconds);
                        if current < candle.timestamp {
                            missing.push(current);
                        }
                    }
                }
            }
        }

        Self {
            missing_candles: missing,
            duplicates,
            outliers,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.missing_candles.is_empty() && self.duplicates.is_empty() && self.outliers.is_empty()
    }
}
