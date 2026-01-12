use async_trait::async_trait;
use chrono::{DateTime, Utc};
use thiserror::Error;
use trading_core::{Candle, Market, Symbol, Timeframe};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorporateAction {
    pub symbol: Symbol,
    pub action_type: ActionType,
    pub ex_date: chrono::NaiveDate,
    pub record_date: Option<chrono::NaiveDate>,
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionType {
    Split { ratio: rust_decimal::Decimal },
    Dividend { amount: rust_decimal::Decimal },
    Merger,
    Delisting,
}

#[async_trait]
pub trait DataProvider: Send + Sync {
    /// Fetch OHLCV candles for a symbol
    async fn fetch_ohlcv(
        &self,
        symbol: &Symbol,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<Vec<Candle>, ProviderError>;

    /// Fetch corporate actions for a symbol
    async fn fetch_actions(&self, symbol: &Symbol) -> Result<Vec<CorporateAction>, ProviderError>;

    /// Get the market this provider supports
    fn market(&self) -> Market;

    /// Get provider name
    fn name(&self) -> &str;
}

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("Network error: {0}")]
    Network(String),
    #[error("Invalid symbol: {0}")]
    InvalidSymbol(String),
    #[error("Rate limit exceeded")]
    RateLimit,
    #[error("Provider error: {0}")]
    Other(String),
}

use serde::{Deserialize, Serialize};
