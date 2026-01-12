use crate::provider::DataProvider;
use crate::quality::DataQualityCheck;
use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use tracing::{info, warn};
use trading_core::{Candle, Symbol, Timeframe};

pub struct IngestionPipeline {
    pool: PgPool,
}

impl IngestionPipeline {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn ingest<P: DataProvider + ?Sized>(
        &self,
        provider: &P,
        symbol: &Symbol,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<usize> {
        info!("Fetching data for {} from {} to {}", symbol, start, end);

        let candles = provider.fetch_ohlcv(symbol, start, end, timeframe).await?;

        info!("Fetched {} candles", candles.len());

        // Quality check
        let quality = DataQualityCheck::check(&candles, timeframe_seconds(timeframe));
        if !quality.is_valid() {
            warn!(
                "Data quality issues: {} missing, {} duplicates, {} outliers",
                quality.missing_candles.len(),
                quality.duplicates.len(),
                quality.outliers.len()
            );
        }

        // Store in database
        let count = self.store_candles(symbol, &candles, timeframe).await?;

        info!("Stored {} candles for {}", count, symbol);
        Ok(count)
    }

    pub async fn get_first_candle(&self, pool: &PgPool, symbol: &Symbol) -> Result<Option<Candle>> {
        let row = sqlx::query(
            r#"
            SELECT timestamp, open, high, low, close, volume
            FROM candles
            WHERE symbol = $1 AND market = $2
            ORDER BY timestamp ASC
            LIMIT 1
            "#,
        )
        .bind(&symbol.ticker)
        .bind(symbol.market.as_str())
        .fetch_optional(pool)
        .await?;

        if let Some(row) = row {
            Ok(Some(Candle::new(
                row.get("timestamp"),
                row.get("open"),
                row.get("high"),
                row.get("low"),
                row.get("close"),
                row.get("volume"),
            )))
        } else {
            Ok(None)
        }
    }

    pub async fn get_last_candle(&self, pool: &PgPool, symbol: &Symbol) -> Result<Option<Candle>> {
        let row = sqlx::query(
            r#"
            SELECT timestamp, open, high, low, close, volume
            FROM candles
            WHERE symbol = $1 AND market = $2
            ORDER BY timestamp DESC
            LIMIT 1
            "#,
        )
        .bind(&symbol.ticker)
        .bind(symbol.market.as_str())
        .fetch_optional(pool)
        .await?;

        if let Some(row) = row {
            Ok(Some(Candle::new(
                row.get("timestamp"),
                row.get("open"),
                row.get("high"),
                row.get("low"),
                row.get("close"),
                row.get("volume"),
            )))
        } else {
            Ok(None)
        }
    }

    async fn store_candles(
        &self,
        symbol: &Symbol,
        candles: &[Candle],
        timeframe: Timeframe,
    ) -> Result<usize> {
        // Use INSERT ... ON CONFLICT to handle duplicates
        let mut count = 0;
        for candle in candles {
            sqlx::query(
                r#"
                INSERT INTO candles (symbol, market, timeframe, timestamp, open, high, low, close, volume)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                ON CONFLICT (symbol, market, timeframe, timestamp) DO UPDATE
                SET open = EXCLUDED.open, high = EXCLUDED.high, low = EXCLUDED.low,
                    close = EXCLUDED.close, volume = EXCLUDED.volume
                "#,
            )
            .bind(&symbol.ticker)
            .bind(symbol.market.as_str())
            .bind(timeframe.as_str())
            .bind(candle.timestamp)
            .bind(candle.open)
            .bind(candle.high)
            .bind(candle.low)
            .bind(candle.close)
            .bind(candle.volume)
            .execute(&self.pool)
            .await?;
            count += 1;
        }
        Ok(count)
    }
}

fn timeframe_seconds(timeframe: Timeframe) -> i64 {
    match timeframe {
        Timeframe::Minute1 => 60,
        Timeframe::Minute5 => 300,
        Timeframe::Minute15 => 900,
        Timeframe::Minute30 => 1800,
        Timeframe::Hour1 => 3600,
        Timeframe::Hour4 => 14400,
        Timeframe::Day1 => 86400,
        Timeframe::Week1 => 604800,
        Timeframe::Month1 => 2592000, // Approximate
    }
}
