use crate::provider::{CorporateAction, DataProvider, ProviderError};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use trading_core::{Candle, Market, Symbol, Timeframe};

pub struct TadawulProvider {
    // In a real implementation, this would hold API credentials, HTTP client, etc.
}

impl TadawulProvider {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl DataProvider for TadawulProvider {
    async fn fetch_ohlcv(
        &self,
        symbol: &Symbol,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<Vec<Candle>, ProviderError> {
        // STUB: Generate mock data for demonstration
        // In production, this would call Tadawul API or a data vendor

        if symbol.market != Market::TADAWUL {
            return Err(ProviderError::InvalidSymbol(format!(
                "TadawulProvider only supports TADAWUL market, got {:?}",
                symbol.market
            )));
        }

        let mut candles = Vec::new();
        let mut current = start;
        let interval = timeframe_duration(timeframe);
        let mut price = dec!(50.0); // Starting price (SAR)

        while current <= end {
            // Simple random walk for mock data
            let change = (rand::random::<f64>() - 0.5) * 1.5;
            price = price + Decimal::from_f64_retain(change).unwrap_or(dec!(0));
            if price < dec!(1.0) {
                price = dec!(1.0);
            }

            let high =
                price + Decimal::from_f64_retain(rand::random::<f64>() * 1.5).unwrap_or(dec!(0));
            let low =
                price - Decimal::from_f64_retain(rand::random::<f64>() * 1.5).unwrap_or(dec!(0));
            let volume = Decimal::from(rand::random_u32() % 500000 + 5000);

            candles.push(Candle::new(current, price, high, low, price, volume));

            current = current + interval;
        }

        Ok(candles)
    }

    async fn fetch_actions(&self, _symbol: &Symbol) -> Result<Vec<CorporateAction>, ProviderError> {
        // STUB: Return empty for now
        Ok(Vec::new())
    }

    fn market(&self) -> Market {
        Market::TADAWUL
    }

    fn name(&self) -> &str {
        "TadawulProvider"
    }
}

fn timeframe_duration(timeframe: Timeframe) -> Duration {
    match timeframe {
        Timeframe::Minute1 => Duration::minutes(1),
        Timeframe::Minute5 => Duration::minutes(5),
        Timeframe::Minute15 => Duration::minutes(15),
        Timeframe::Minute30 => Duration::minutes(30),
        Timeframe::Hour1 => Duration::hours(1),
        Timeframe::Hour4 => Duration::hours(4),
        Timeframe::Day1 => Duration::days(1),
        Timeframe::Week1 => Duration::weeks(1),
        Timeframe::Month1 => Duration::days(30),
    }
}

// Simple PRNG for mock data (not cryptographically secure)
mod rand {
    use std::cell::Cell;
    thread_local! {
        static STATE: Cell<u64> = Cell::new(987654321);
    }

    pub fn random<T>() -> T
    where
        T: From<f64>,
    {
        STATE.with(|s| {
            let mut x = s.get();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            s.set(x);
            T::from((x as f64) / (u64::MAX as f64))
        })
    }

    pub fn random_u32() -> u32 {
        STATE.with(|s| {
            let mut x = s.get();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            s.set(x);
            x as u32
        })
    }
}
