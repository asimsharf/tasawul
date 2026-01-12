use crate::provider::{CorporateAction, DataProvider, ProviderError};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use std::time::Duration as StdDuration;
use trading_core::{Candle, Market, Symbol, Timeframe};
use tracing::{debug, warn};

/// Yahoo Finance data provider (unauthenticated, public API)
/// 
/// Uses yfinance-style API endpoints. Note: This is a public endpoint
/// that may have rate limits. For production, consider using official
/// Yahoo Finance API or a data vendor.
pub struct YahooFinanceProvider {
    client: reqwest::Client,
    base_url: String,
}

impl YahooFinanceProvider {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(StdDuration::from_secs(30))
            .user_agent("Mozilla/5.0 (compatible; TradingPlatform/1.0)")
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: "https://query1.finance.yahoo.com/v8/finance/chart".to_string(),
        }
    }

    /// Fetch data from Yahoo Finance API
    async fn fetch_data(
        &self,
        symbol: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        interval: &str,
    ) -> Result<YahooResponse, ProviderError> {
        let start_ts = start.timestamp();
        let end_ts = end.timestamp();

        let url = format!(
            "{}/{}?period1={}&period2={}&interval={}",
            self.base_url, symbol, start_ts, end_ts, interval
        );

        debug!("Fetching from Yahoo Finance: {}", url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ProviderError::Network(format!("Request failed: {}", e)))?;

        if response.status() == 429 {
            return Err(ProviderError::RateLimit);
        }

        if !response.status().is_success() {
            return Err(ProviderError::Network(format!(
                "HTTP error: {}",
                response.status()
            )));
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| ProviderError::Network(format!("Failed to parse JSON: {}", e)))?;

        // Parse Yahoo Finance response structure
        let chart = json
            .get("chart")
            .and_then(|c| c.get("result"))
            .and_then(|r| r.as_array())
            .and_then(|a| a.first())
            .ok_or_else(|| ProviderError::Other("Invalid response structure".to_string()))?;

        let timestamps = chart
            .get("timestamp")
            .and_then(|t| t.as_array())
            .ok_or_else(|| ProviderError::Other("Missing timestamp array".to_string()))?;

        let indicators = chart
            .get("indicators")
            .and_then(|i| i.get("quote"))
            .and_then(|q| q.as_array())
            .and_then(|a| a.first())
            .ok_or_else(|| ProviderError::Other("Missing indicators".to_string()))?;

        let opens = indicators
            .get("open")
            .and_then(|o| o.as_array())
            .ok_or_else(|| ProviderError::Other("Missing open array".to_string()))?;
        let highs = indicators
            .get("high")
            .and_then(|h| h.as_array())
            .ok_or_else(|| ProviderError::Other("Missing high array".to_string()))?;
        let lows = indicators
            .get("low")
            .and_then(|l| l.as_array())
            .ok_or_else(|| ProviderError::Other("Missing low array".to_string()))?;
        let closes = indicators
            .get("close")
            .and_then(|c| c.as_array())
            .ok_or_else(|| ProviderError::Other("Missing close array".to_string()))?;
        let volumes = indicators
            .get("volume")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ProviderError::Other("Missing volume array".to_string()))?;

        Ok(YahooResponse {
            timestamps: timestamps.clone(),
            opens: opens.clone(),
            highs: highs.clone(),
            lows: lows.clone(),
            closes: closes.clone(),
            volumes: volumes.clone(),
        })
    }

    fn timeframe_to_interval(timeframe: Timeframe) -> &'static str {
        match timeframe {
            Timeframe::Minute1 => "1m",
            Timeframe::Minute5 => "5m",
            Timeframe::Minute15 => "15m",
            Timeframe::Minute30 => "30m",
            Timeframe::Hour1 => "1h",
            Timeframe::Hour4 => "4h",
            Timeframe::Day1 => "1d",
            Timeframe::Week1 => "1wk",
            Timeframe::Month1 => "1mo",
        }
    }
}

#[derive(Debug)]
struct YahooResponse {
    timestamps: serde_json::Value,
    opens: serde_json::Value,
    highs: serde_json::Value,
    lows: serde_json::Value,
    closes: serde_json::Value,
    volumes: serde_json::Value,
}

#[async_trait]
impl DataProvider for YahooFinanceProvider {
    async fn fetch_ohlcv(
        &self,
        symbol: &Symbol,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<Vec<Candle>, ProviderError> {
        if symbol.market != Market::US {
            return Err(ProviderError::InvalidSymbol(format!(
                "YahooFinanceProvider only supports US market, got {:?}",
                symbol.market
            )));
        }

        // For now, only support daily candles (1d)
        // Yahoo Finance API supports intraday but requires different endpoints
        if timeframe != Timeframe::Day1 {
            warn!(
                "YahooFinanceProvider: Only daily (1d) timeframe supported, got {:?}. Falling back to daily.",
                timeframe
            );
        }

        let interval = Self::timeframe_to_interval(Timeframe::Day1);

        // Retry logic with exponential backoff
        let mut retries = 3;
        let mut delay = Duration::seconds(1);

        loop {
            match self.fetch_data(&symbol.ticker, start, end, interval).await {
                Ok(response) => {
                    return Self::parse_response(response, start, end);
                }
                Err(ProviderError::RateLimit) if retries > 0 => {
                    warn!("Rate limited, retrying in {:?}...", delay);
                    tokio::time::sleep(delay.to_std().unwrap_or(StdDuration::from_secs(1))).await;
                    delay = delay * 2; // Exponential backoff
                    retries -= 1;
                }
                Err(e) => return Err(e),
            }
        }
    }

    async fn fetch_actions(&self, _symbol: &Symbol) -> Result<Vec<CorporateAction>, ProviderError> {
        // STUB: Corporate actions not implemented yet
        Ok(Vec::new())
    }

    fn market(&self) -> Market {
        Market::US
    }

    fn name(&self) -> &str {
        "YahooFinanceProvider"
    }
}

impl YahooFinanceProvider {
    fn parse_response(
        response: YahooResponse,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<Candle>, ProviderError> {
        let timestamps = response
            .timestamps
            .as_array()
            .ok_or_else(|| ProviderError::Other("Invalid timestamps".to_string()))?;
        let opens = response
            .opens
            .as_array()
            .ok_or_else(|| ProviderError::Other("Invalid opens".to_string()))?;
        let highs = response
            .highs
            .as_array()
            .ok_or_else(|| ProviderError::Other("Invalid highs".to_string()))?;
        let lows = response
            .lows
            .as_array()
            .ok_or_else(|| ProviderError::Other("Invalid lows".to_string()))?;
        let closes = response
            .closes
            .as_array()
            .ok_or_else(|| ProviderError::Other("Invalid closes".to_string()))?;
        let volumes = response
            .volumes
            .as_array()
            .ok_or_else(|| ProviderError::Other("Invalid volumes".to_string()))?;

        let mut candles = Vec::new();

        for i in 0..timestamps.len() {
            // Skip null values (missing data)
            if timestamps[i].is_null()
                || opens[i].is_null()
                || highs[i].is_null()
                || lows[i].is_null()
                || closes[i].is_null()
                || volumes[i].is_null()
            {
                continue;
            }

            let ts = timestamps[i]
                .as_i64()
                .ok_or_else(|| ProviderError::Other("Invalid timestamp".to_string()))?;
            let timestamp = DateTime::from_timestamp(ts, 0)
                .ok_or_else(|| ProviderError::Other("Invalid timestamp conversion".to_string()))?;

            // Filter to requested date range
            if timestamp < start || timestamp > end {
                continue;
            }

            let open = Self::parse_decimal(&opens[i])?;
            let high = Self::parse_decimal(&highs[i])?;
            let low = Self::parse_decimal(&lows[i])?;
            let close = Self::parse_decimal(&closes[i])?;
            let volume = Self::parse_decimal(&volumes[i])?;

            // Validate OHLC
            if high < low || high < open || high < close || low > open || low > close {
                warn!("Invalid OHLC data at {}, skipping", timestamp);
                continue;
            }

            candles.push(Candle::new(timestamp, open, high, low, close, volume));
        }

        // Sort by timestamp (Yahoo may return unsorted)
        candles.sort_by_key(|c| c.timestamp);

        debug!("Parsed {} candles from Yahoo Finance", candles.len());
        Ok(candles)
    }

    fn parse_decimal(value: &serde_json::Value) -> Result<Decimal, ProviderError> {
        if value.is_null() {
            return Err(ProviderError::Other("Null value".to_string()));
        }

        if let Some(f) = value.as_f64() {
            Decimal::from_f64_retain(f)
                .ok_or_else(|| ProviderError::Other("Failed to convert f64 to Decimal".to_string()))
        } else if let Some(i) = value.as_i64() {
            Ok(Decimal::from(i))
        } else {
            Err(ProviderError::Other(format!(
                "Cannot convert to Decimal: {:?}",
                value
            )))
        }
    }
}

impl Default for YahooFinanceProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use trading_core::{Market, Symbol, Timeframe};

    #[test]
    #[ignore] // Only run when RUN_LIVE_TESTS=1
    fn test_yahoo_finance_fetch_real_data() {
        // This test requires network access and should be gated by env var
        if std::env::var("RUN_LIVE_TESTS").is_err() {
            return;
        }

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let provider = YahooFinanceProvider::new();
            let symbol = Symbol::new(Market::US, "AAPL");

            let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
            let end = Utc.with_ymd_and_hms(2024, 1, 31, 23, 59, 59).unwrap();

            let result = provider
                .fetch_ohlcv(&symbol, start, end, Timeframe::Day1)
                .await;

            match result {
                Ok(candles) => {
                    assert!(!candles.is_empty(), "Should fetch at least some candles");
                    println!("Fetched {} candles from Yahoo Finance", candles.len());
                    
                    // Verify candle structure
                    for candle in &candles {
                        assert!(candle.high >= candle.low);
                        assert!(candle.high >= candle.open);
                        assert!(candle.high >= candle.close);
                        assert!(candle.low <= candle.open);
                        assert!(candle.low <= candle.close);
                        assert!(candle.volume >= rust_decimal::Decimal::ZERO);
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

