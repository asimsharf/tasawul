use crate::provider::{CorporateAction, DataProvider, ProviderError};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use chrono_tz::America::New_York;
use csv::ReaderBuilder;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::io::Cursor;
use std::time::Duration as StdDuration;
use tracing::{debug, warn};
use trading_core::{Candle, Market, Symbol, Timeframe};

/// Stooq.com data provider (unauthenticated, public API)
///
/// Fetches daily OHLCV data from Stooq's CSV endpoint.
/// No API key required. Rate limits may apply.
pub struct StooqProvider {
    client: reqwest::Client,
    base_url: String,
}

impl StooqProvider {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(StdDuration::from_secs(30))
            .user_agent("Mozilla/5.0 (compatible; TradingPlatform/1.0)")
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: "https://stooq.com/q/d/l".to_string(),
        }
    }

    /// Fetch data from Stooq API
    async fn fetch_data(
        &self,
        symbol: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<String, ProviderError> {
        // Stooq expects dates in YYYYMMDD format
        let start_str = start.format("%Y%m%d").to_string();
        let end_str = end.format("%Y%m%d").to_string();

        // Stooq uses .US suffix for US stocks
        let stooq_symbol = if !symbol.ends_with(".US") {
            format!("{}.US", symbol)
        } else {
            symbol.to_string()
        };

        let url = format!(
            "{}/?s={}&d1={}&d2={}&i=d",
            self.base_url, stooq_symbol, start_str, end_str
        );

        debug!("Fetching from Stooq: {}", url);

        let mut retries = 3;
        let mut delay = StdDuration::from_secs(1);

        loop {
            let response = self.client.get(&url).send().await;

            match response {
                Ok(resp) => {
                    if resp.status() == 429 {
                        if retries > 0 {
                            warn!("Rate limited, retrying in {:?}...", delay);
                            tokio::time::sleep(delay).await;
                            delay *= 2;
                            retries -= 1;
                            continue;
                        }
                        return Err(ProviderError::RateLimit);
                    }

                    if !resp.status().is_success() {
                        return Err(ProviderError::Network(format!(
                            "HTTP error: {}",
                            resp.status()
                        )));
                    }

                    let text = resp.text().await.map_err(|e| {
                        ProviderError::Network(format!("Failed to read response: {}", e))
                    })?;

                    // Check if response is empty or error message
                    if text.trim().is_empty() {
                        return Err(ProviderError::Other(
                            "Empty response from Stooq".to_string(),
                        ));
                    }

                    // Stooq may return error messages in the CSV
                    if text.contains("No data") || text.contains("ERROR") {
                        return Err(ProviderError::InvalidSymbol(format!(
                            "No data available for symbol: {}",
                            symbol
                        )));
                    }

                    return Ok(text);
                }
                Err(e) if retries > 0 => {
                    warn!("Request failed, retrying: {}", e);
                    tokio::time::sleep(delay).await;
                    delay *= 2;
                    retries -= 1;
                }
                Err(e) => {
                    return Err(ProviderError::Network(format!("Request failed: {}", e)));
                }
            }
        }
    }

    /// Parse Stooq CSV response
    fn parse_csv(&self, csv_text: &str, _symbol: &Symbol) -> Result<Vec<Candle>, ProviderError> {
        let mut reader = ReaderBuilder::new()
            .has_headers(true)
            .from_reader(Cursor::new(csv_text));

        let mut candles = Vec::new();
        let mut prev_timestamp: Option<DateTime<Utc>> = None;

        for (line_num, result) in reader.records().enumerate() {
            let record = result.map_err(|e| {
                ProviderError::Other(format!("CSV parse error at line {}: {}", line_num + 2, e))
            })?;

            // Stooq CSV format: Date,Open,High,Low,Close,Volume
            if record.len() < 6 {
                warn!(
                    "Skipping invalid row at line {}: insufficient columns",
                    line_num + 2
                );
                continue;
            }

            // Parse date (format: YYYY-MM-DD)
            let date_str = record.get(0).ok_or_else(|| {
                ProviderError::Other(format!("Missing date at line {}", line_num + 2))
            })?;

            let date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d").map_err(|e| {
                ProviderError::Other(format!(
                    "Invalid date format at line {}: {}",
                    line_num + 2,
                    e
                ))
            })?;

            // Convert to UTC timestamp (end of trading day in ET timezone)
            // US market closes at 16:00 ET, convert to UTC (handles DST automatically)
            let et_datetime = New_York
                .from_local_datetime(&date.and_hms_opt(16, 0, 0).ok_or_else(|| {
                    ProviderError::Other(format!("Invalid date/time at line {}", line_num + 2))
                })?)
                .single()
                .ok_or_else(|| {
                    ProviderError::Other(format!(
                        "Ambiguous timezone conversion at line {}",
                        line_num + 2
                    ))
                })?;
            let timestamp = et_datetime.with_timezone(&Utc);

            // Check for non-increasing timestamps
            if let Some(prev_ts) = prev_timestamp {
                if timestamp < prev_ts {
                    warn!(
                        "Non-increasing timestamp at line {}: {} < {}",
                        line_num + 2,
                        timestamp,
                        prev_ts
                    );
                    // Skip this row
                    continue;
                }
            }
            prev_timestamp = Some(timestamp);

            // Parse prices
            let open = Self::parse_decimal(record.get(1), line_num + 2, "open")?;
            let high = Self::parse_decimal(record.get(2), line_num + 2, "high")?;
            let low = Self::parse_decimal(record.get(3), line_num + 2, "low")?;
            let close = Self::parse_decimal(record.get(4), line_num + 2, "close")?;
            let volume = Self::parse_decimal(record.get(5), line_num + 2, "volume")?;

            // Validate prices (must be positive)
            if open <= dec!(0) || high <= dec!(0) || low <= dec!(0) || close <= dec!(0) {
                warn!(
                    "Invalid price (non-positive) at line {}: O={}, H={}, L={}, C={}",
                    line_num + 2,
                    open,
                    high,
                    low,
                    close
                );
                continue;
            }

            // Validate OHLC relationships
            if high < low || high < open || high < close || low > open || low > close {
                warn!(
                    "Invalid OHLC relationships at line {}: O={}, H={}, L={}, C={}",
                    line_num + 2,
                    open,
                    high,
                    low,
                    close
                );
                continue;
            }

            // Volume can be zero (no trading), but should be non-negative
            if volume < dec!(0) {
                warn!(
                    "Invalid volume (negative) at line {}: {}",
                    line_num + 2,
                    volume
                );
                continue;
            }

            candles.push(Candle::new(timestamp, open, high, low, close, volume));
        }

        // Sort by timestamp (CSV may not be sorted)
        candles.sort_by_key(|c| c.timestamp);

        debug!("Parsed {} candles from Stooq", candles.len());
        Ok(candles)
    }

    fn parse_decimal(
        value: Option<&str>,
        line_num: usize,
        field: &str,
    ) -> Result<Decimal, ProviderError> {
        let s = value.ok_or_else(|| {
            ProviderError::Other(format!("Missing {} at line {}", field, line_num))
        })?;

        // Handle empty strings
        if s.trim().is_empty() {
            return Err(ProviderError::Other(format!(
                "Empty {} at line {}",
                field, line_num
            )));
        }

        s.parse::<Decimal>().map_err(|e| {
            ProviderError::Other(format!(
                "Invalid {} value '{}' at line {}: {}",
                field, s, line_num, e
            ))
        })
    }
}

#[async_trait]
impl DataProvider for StooqProvider {
    async fn fetch_ohlcv(
        &self,
        symbol: &Symbol,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<Vec<Candle>, ProviderError> {
        if symbol.market != Market::US {
            return Err(ProviderError::InvalidSymbol(format!(
                "StooqProvider only supports US market, got {:?}",
                symbol.market
            )));
        }

        // Stooq only supports daily data
        if timeframe != Timeframe::Day1 {
            warn!(
                "StooqProvider: Only daily (1d) timeframe supported, got {:?}. Using daily.",
                timeframe
            );
        }

        let csv_text = self.fetch_data(&symbol.ticker, start, end).await?;

        if csv_text.trim().is_empty() {
            return Ok(Vec::new());
        }

        self.parse_csv(&csv_text, symbol)
    }

    async fn fetch_actions(&self, _symbol: &Symbol) -> Result<Vec<CorporateAction>, ProviderError> {
        // STUB: Corporate actions not implemented yet
        Ok(Vec::new())
    }

    fn market(&self) -> Market {
        Market::US
    }

    fn name(&self) -> &str {
        "StooqProvider"
    }
}

impl Default for StooqProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Timelike, Utc};

    #[test]
    fn test_stooq_parse_csv_fixture() {
        let provider = StooqProvider::new();
        let symbol = Symbol::new(Market::US, "AAPL");

        // Sample Stooq CSV format
        let csv_fixture = r#"Date,Open,High,Low,Close,Volume
2024-01-02,185.59,186.89,185.17,186.19,52485800
2024-01-03,185.19,186.21,184.75,185.14,40868400
2024-01-04,185.88,188.13,185.17,186.19,56099000"#;

        let result = provider.parse_csv(csv_fixture, &symbol);

        match result {
            Ok(candles) => {
                assert_eq!(candles.len(), 3);
                assert_eq!(candles[0].open, dec!(185.59));
                assert_eq!(candles[0].close, dec!(186.19));
                assert_eq!(candles[0].high, dec!(186.89));
                assert_eq!(candles[0].low, dec!(185.17));

                // Verify timestamps are in UTC and properly converted from ET
                // 2024-01-02 16:00 ET = 2024-01-02 21:00 UTC (EST, no DST in January)
                assert_eq!(
                    candles[0].timestamp.date_naive(),
                    chrono::NaiveDate::from_ymd_opt(2024, 1, 2).unwrap()
                );
                assert_eq!(candles[0].timestamp.hour(), 21); // 16:00 EST = 21:00 UTC

                // Verify chronological order
                for i in 1..candles.len() {
                    assert!(candles[i].timestamp >= candles[i - 1].timestamp);
                }
            }
            Err(e) => panic!("Failed to parse CSV fixture: {}", e),
        }
    }

    #[test]
    #[ignore] // Only run when RUN_LIVE_TESTS=1
    fn test_stooq_fetch_real_data() {
        if std::env::var("RUN_LIVE_TESTS").is_err() {
            return;
        }

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let provider = StooqProvider::new();
            let symbol = Symbol::new(Market::US, "AAPL");

            let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
            let end = Utc.with_ymd_and_hms(2024, 1, 31, 23, 59, 59).unwrap();

            let result = provider
                .fetch_ohlcv(&symbol, start, end, Timeframe::Day1)
                .await;

            match result {
                Ok(candles) => {
                    assert!(!candles.is_empty(), "Should fetch at least some candles");
                    println!("Fetched {} candles from Stooq", candles.len());

                    // Verify candle structure
                    for candle in &candles {
                        assert!(candle.high >= candle.low);
                        assert!(candle.high >= candle.open);
                        assert!(candle.high >= candle.close);
                        assert!(candle.low <= candle.open);
                        assert!(candle.low <= candle.close);
                        assert!(candle.volume >= rust_decimal::Decimal::ZERO);
                        assert!(candle.open > dec!(0));
                        assert!(candle.close > dec!(0));
                    }

                    // Verify chronological order
                    for i in 1..candles.len() {
                        assert!(
                            candles[i].timestamp >= candles[i - 1].timestamp,
                            "Candles should be in chronological order"
                        );
                    }

                    // Verify date range
                    assert!(
                        candles.first().unwrap().timestamp >= start,
                        "First candle should be >= start date"
                    );
                    assert!(
                        candles.last().unwrap().timestamp <= end,
                        "Last candle should be <= end date"
                    );
                }
                Err(e) => {
                    panic!("Failed to fetch data: {}", e);
                }
            }
        });
    }
}
