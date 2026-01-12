use crate::provider::{DataProvider, ProviderError};
use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use trading_core::{Candle, Market, Symbol, Timeframe};

/// Database-backed DataProvider that loads candles from TimescaleDB
pub struct DatabaseProvider {
    pool: PgPool,
    market: Market,
}

impl DatabaseProvider {
    pub fn new(pool: PgPool, market: Market) -> Self {
        Self { pool, market }
    }
}

#[async_trait]
impl DataProvider for DatabaseProvider {
    async fn fetch_ohlcv(
        &self,
        symbol: &Symbol,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<Vec<Candle>, ProviderError> {
        // Ensure symbol matches provider's market
        if symbol.market != self.market {
            return Err(ProviderError::InvalidSymbol(format!(
                "Symbol {} is for market {:?}, but provider is for {:?}",
                symbol, symbol.market, self.market
            )));
        }

        let rows = sqlx::query!(
            r#"
            SELECT timestamp, open, high, low, close, volume
            FROM candles
            WHERE symbol = $1 AND market = $2 AND timeframe = $3
              AND timestamp >= $4 AND timestamp <= $5
            ORDER BY timestamp ASC
            "#,
            symbol.ticker,
            symbol.market.as_str(),
            timeframe.as_str(),
            start,
            end
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| ProviderError::Other(format!("Database error: {}", e)))?;

        let candles: Vec<Candle> = rows
            .into_iter()
            .map(|row| {
                Candle::new(
                    row.timestamp,
                    row.open,
                    row.high,
                    row.low,
                    row.close,
                    row.volume,
                )
            })
            .collect();

        Ok(candles)
    }

    async fn fetch_actions(
        &self,
        _symbol: &Symbol,
    ) -> Result<Vec<crate::provider::CorporateAction>, ProviderError> {
        // Corporate actions not yet implemented in database
        Ok(vec![])
    }

    fn market(&self) -> Market {
        self.market
    }

    fn name(&self) -> &str {
        "database"
    }
}
