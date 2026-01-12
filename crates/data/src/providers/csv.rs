use crate::provider::{CorporateAction, DataProvider, ProviderError};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use chrono_tz::Asia::Riyadh;
use csv::ReaderBuilder;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::fs::File;
use std::path::{Path, PathBuf};
use tracing::{debug, warn};
use trading_core::{Candle, Market, Symbol, Timeframe};

/// Tadawul CSV data provider
///
/// Reads OHLCV data from local CSV files.
/// Expected CSV format: Date,Open,High,Low,Close,Volume (with optional Symbol column)
pub struct TadawulCsvProvider {
    csv_path: PathBuf,
    filename_pattern: Option<String>,
}

impl TadawulCsvProvider {
    pub fn new<P: AsRef<Path>>(csv_path: P) -> Self {
        Self {
            csv_path: csv_path.as_ref().to_path_buf(),
            filename_pattern: None,
        }
    }

    pub fn with_filename_pattern<P: AsRef<Path>>(csv_path: P, pattern: String) -> Self {
        Self {
            csv_path: csv_path.as_ref().to_path_buf(),
            filename_pattern: Some(pattern),
        }
    }

    /// Find CSV file for symbol
    fn find_csv_file(&self, symbol: &Symbol) -> Result<PathBuf, ProviderError> {
        // Try pattern-based filename first
        if let Some(ref pattern) = self.filename_pattern {
            let filename = pattern.replace("{symbol}", &symbol.ticker);
            let path = self.csv_path.join(&filename);
            if path.exists() {
                return Ok(path);
            }
        }

        // Try direct filename: {symbol}.csv
        let direct_path = self.csv_path.join(format!("{}.csv", symbol.ticker));
        if direct_path.exists() {
            return Ok(direct_path);
        }

        // Try single CSV file with symbol column
        let single_file = self.csv_path.join("tadawul.csv");
        if single_file.exists() {
            return Ok(single_file);
        }

        Err(ProviderError::InvalidSymbol(format!(
            "No CSV file found for symbol {} in {}",
            symbol.ticker,
            self.csv_path.display()
        )))
    }

    /// Parse CSV file
    fn parse_csv(&self, file_path: &Path, symbol: &Symbol) -> Result<Vec<Candle>, ProviderError> {
        let file = File::open(file_path).map_err(|e| {
            ProviderError::Other(format!(
                "Failed to open CSV file {}: {}",
                file_path.display(),
                e
            ))
        })?;

        let mut reader = ReaderBuilder::new().has_headers(true).from_reader(file);

        let headers = reader
            .headers()
            .map_err(|e| ProviderError::Other(format!("Failed to read CSV headers: {}", e)))?;

        // Detect column indices
        let date_idx = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case("date") || h.eq_ignore_ascii_case("timestamp"))
            .ok_or_else(|| {
                ProviderError::Other("CSV missing 'Date' or 'Timestamp' column".to_string())
            })?;

        let open_idx = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case("open"))
            .ok_or_else(|| ProviderError::Other("CSV missing 'Open' column".to_string()))?;

        let high_idx = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case("high"))
            .ok_or_else(|| ProviderError::Other("CSV missing 'High' column".to_string()))?;

        let low_idx = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case("low"))
            .ok_or_else(|| ProviderError::Other("CSV missing 'Low' column".to_string()))?;

        let close_idx = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case("close"))
            .ok_or_else(|| ProviderError::Other("CSV missing 'Close' column".to_string()))?;

        let volume_idx = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case("volume"))
            .ok_or_else(|| ProviderError::Other("CSV missing 'Volume' column".to_string()))?;

        // Optional symbol column (for multi-symbol files)
        let symbol_idx = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case("symbol") || h.eq_ignore_ascii_case("ticker"));

        let mut candles = Vec::new();
        let mut prev_timestamp: Option<DateTime<Utc>> = None;

        for (line_num, result) in reader.records().enumerate() {
            let record = result.map_err(|e| {
                ProviderError::Other(format!("CSV parse error at line {}: {}", line_num + 2, e))
            })?;

            // Filter by symbol if symbol column exists
            if let Some(sym_idx) = symbol_idx {
                if let Some(record_symbol) = record.get(sym_idx) {
                    if record_symbol.trim() != symbol.ticker {
                        continue;
                    }
                }
            }

            // Parse date
            let date_str = record.get(date_idx).ok_or_else(|| {
                ProviderError::Other(format!("Missing date at line {}", line_num + 2))
            })?;

            let date = NaiveDate::parse_from_str(date_str.trim(), "%Y-%m-%d")
                .or_else(|_| NaiveDate::parse_from_str(date_str.trim(), "%Y/%m/%d"))
                .or_else(|_| NaiveDate::parse_from_str(date_str.trim(), "%d-%m-%Y"))
                .map_err(|e| {
                    ProviderError::Other(format!(
                        "Invalid date format '{}' at line {}: {}",
                        date_str,
                        line_num + 2,
                        e
                    ))
                })?;

            // Convert to UTC timestamp (end of trading day for Tadawul: 15:00 AST = 12:00 UTC)
            // Use chrono-tz for proper timezone handling
            let riyadh_datetime = Riyadh
                .from_local_datetime(&date.and_hms_opt(15, 0, 0).ok_or_else(|| {
                    ProviderError::Other(format!("Invalid date/time at line {}", line_num + 2))
                })?)
                .single()
                .ok_or_else(|| {
                    ProviderError::Other(format!(
                        "Ambiguous timezone conversion at line {}",
                        line_num + 2
                    ))
                })?;
            let timestamp = riyadh_datetime.with_timezone(&Utc);

            // Check for non-increasing timestamps
            if let Some(prev_ts) = prev_timestamp {
                if timestamp < prev_ts {
                    warn!(
                        "Non-increasing timestamp at line {}: {} < {}",
                        line_num + 2,
                        timestamp,
                        prev_ts
                    );
                    continue;
                }
            }
            prev_timestamp = Some(timestamp);

            // Parse prices
            let open = Self::parse_decimal(record.get(open_idx), line_num + 2, "open")?;
            let high = Self::parse_decimal(record.get(high_idx), line_num + 2, "high")?;
            let low = Self::parse_decimal(record.get(low_idx), line_num + 2, "low")?;
            let close = Self::parse_decimal(record.get(close_idx), line_num + 2, "close")?;
            let volume = Self::parse_decimal(record.get(volume_idx), line_num + 2, "volume")?;

            // Validate prices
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

        // Sort by timestamp
        candles.sort_by_key(|c| c.timestamp);

        debug!(
            "Parsed {} candles from CSV file {}",
            candles.len(),
            file_path.display()
        );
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

        if s.trim().is_empty() {
            return Err(ProviderError::Other(format!(
                "Empty {} at line {}",
                field, line_num
            )));
        }

        s.trim().parse::<Decimal>().map_err(|e| {
            ProviderError::Other(format!(
                "Invalid {} value '{}' at line {}: {}",
                field, s, line_num, e
            ))
        })
    }
}

#[async_trait]
impl DataProvider for TadawulCsvProvider {
    async fn fetch_ohlcv(
        &self,
        symbol: &Symbol,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<Vec<Candle>, ProviderError> {
        if symbol.market != Market::TADAWUL {
            return Err(ProviderError::InvalidSymbol(format!(
                "TadawulCsvProvider only supports TADAWUL market, got {:?}",
                symbol.market
            )));
        }

        if timeframe != Timeframe::Day1 {
            warn!(
                "TadawulCsvProvider: Only daily (1d) timeframe supported, got {:?}. Using daily.",
                timeframe
            );
        }

        let csv_file = self.find_csv_file(symbol)?;
        let mut candles = self.parse_csv(&csv_file, symbol)?;

        // Filter by date range
        candles.retain(|c| c.timestamp >= start && c.timestamp <= end);

        Ok(candles)
    }

    async fn fetch_actions(&self, _symbol: &Symbol) -> Result<Vec<CorporateAction>, ProviderError> {
        // STUB: Corporate actions not implemented yet
        Ok(Vec::new())
    }

    fn market(&self) -> Market {
        Market::TADAWUL
    }

    fn name(&self) -> &str {
        "TadawulCsvProvider"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_csv_provider_single_symbol_file() {
        let temp_dir = TempDir::new().unwrap();
        let csv_path = temp_dir.path();

        // Create test CSV file
        let csv_content = r#"Date,Open,High,Low,Close,Volume
2024-01-01,100.0,105.0,99.0,104.0,1000000
2024-01-02,104.0,108.0,103.0,107.0,1100000
2024-01-03,107.0,110.0,106.0,109.0,1200000"#;

        let csv_file = csv_path.join("1120.csv");
        fs::write(&csv_file, csv_content).unwrap();

        let provider = TadawulCsvProvider::new(csv_path);
        let symbol = Symbol::new(Market::TADAWUL, "1120");

        let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2024, 1, 31, 23, 59, 59).unwrap();

        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(provider.fetch_ohlcv(&symbol, start, end, Timeframe::Day1));

        match result {
            Ok(candles) => {
                assert_eq!(candles.len(), 3);
                assert_eq!(candles[0].open, dec!(100.0));
                assert_eq!(candles[0].close, dec!(104.0));
            }
            Err(e) => panic!("Failed to parse CSV: {}", e),
        }
    }

    #[test]
    fn test_csv_provider_multi_symbol_file() {
        let temp_dir = TempDir::new().unwrap();
        let csv_path = temp_dir.path();

        // Create test CSV file with symbol column
        let csv_content = r#"Date,Symbol,Open,High,Low,Close,Volume
2024-01-01,1120,100.0,105.0,99.0,104.0,1000000
2024-01-02,1120,104.0,108.0,103.0,107.0,1100000
2024-01-01,2220,50.0,52.0,49.0,51.0,500000
2024-01-02,2220,51.0,53.0,50.0,52.0,550000"#;

        let csv_file = csv_path.join("tadawul.csv");
        fs::write(&csv_file, csv_content).unwrap();

        let provider = TadawulCsvProvider::new(csv_path);
        let symbol = Symbol::new(Market::TADAWUL, "1120");

        let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2024, 1, 31, 23, 59, 59).unwrap();

        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(provider.fetch_ohlcv(&symbol, start, end, Timeframe::Day1));

        match result {
            Ok(candles) => {
                assert_eq!(candles.len(), 2); // Only 1120 symbol
                assert_eq!(candles[0].open, dec!(100.0));
            }
            Err(e) => panic!("Failed to parse CSV: {}", e),
        }
    }
}
