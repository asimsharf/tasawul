use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::collections::HashMap;
use trading_core::{Candle, Symbol};

#[derive(Debug, Clone)]
pub struct Signal {
    pub symbol: Symbol,
    pub side: SignalSide,
    pub strength: Decimal, // 0.0 to 1.0
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalSide {
    Buy,
    Sell,
    Hold,
}

#[derive(Debug, Clone)]
pub struct StrategyContext {
    pub current_time: DateTime<Utc>,
    pub candles: HashMap<Symbol, Vec<Candle>>,
    pub portfolio_value: Decimal,
    pub positions: HashMap<Symbol, Decimal>, // symbol -> quantity
}

#[async_trait]
pub trait Strategy: Send + Sync {
    /// Generate trading signals based on current market data
    async fn generate_signals(&self, ctx: &StrategyContext) -> Vec<Signal>;

    /// Get strategy name
    fn name(&self) -> &str;

    /// Get minimum candles required for this strategy
    fn min_candles_required(&self) -> usize;
}
