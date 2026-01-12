use crate::strategy::{Signal, SignalSide, Strategy, StrategyContext};
use async_trait::async_trait;
use rust_decimal::{Decimal, MathematicalOps};
use rust_decimal_macros::dec;
use tracing::warn;
use trading_core::{Candle, Symbol};

pub struct TrendFollowingStrategy {
    fast_period: usize,
    slow_period: usize,
    volatility_threshold: Decimal,
}

impl TrendFollowingStrategy {
    pub fn new(fast_period: usize, slow_period: usize, volatility_threshold: Decimal) -> Self {
        Self {
            fast_period,
            slow_period,
            volatility_threshold,
        }
    }

    pub fn default() -> Self {
        Self::new(20, 50, dec!(0.02)) // 20-day and 50-day MA, 2% volatility filter
    }

    fn calculate_ma(candles: &[Candle], period: usize) -> Option<Decimal> {
        if candles.len() < period {
            return None;
        }
        let sum: Decimal = candles.iter().rev().take(period).map(|c| c.close).sum();
        Some(sum / Decimal::from(period))
    }

    fn calculate_volatility(candles: &[Candle], period: usize) -> Option<Decimal> {
        if candles.len() < period + 1 {
            return None;
        }
        let returns: Vec<Decimal> = candles
            .iter()
            .rev()
            .take(period + 1)
            .collect::<Vec<_>>()
            .windows(2)
            .map(|w| (w[0].close - w[1].close) / w[1].close)
            .collect();

        let mean: Decimal = returns.iter().sum::<Decimal>() / Decimal::from(returns.len());
        let variance: Decimal = returns
            .iter()
            .map(|r| (*r - mean) * (*r - mean))
            .sum::<Decimal>()
            / Decimal::from(returns.len());

        // Standard deviation (volatility)
        Some(variance.sqrt().unwrap_or(dec!(0)))
    }

    fn generate_signal_for_symbol(
        &self,
        symbol: &Symbol,
        candles: &[Candle],
        ctx: &StrategyContext,
    ) -> Option<Signal> {
        // Ensure we have enough data (no look-ahead)
        if candles.len() < self.slow_period {
            return None;
        }

        // Calculate moving averages (using only past data)
        let fast_ma = Self::calculate_ma(candles, self.fast_period)?;
        let slow_ma = Self::calculate_ma(candles, self.slow_period)?;

        // Calculate volatility filter
        let volatility = Self::calculate_volatility(candles, self.fast_period).unwrap_or(dec!(0));

        // Only trade if volatility is above threshold (avoid choppy markets)
        if volatility < self.volatility_threshold {
            return None;
        }

        let current_price = candles.last()?.close;
        let prev_fast_ma = if candles.len() > self.fast_period {
            Self::calculate_ma(&candles[..candles.len() - 1], self.fast_period)?
        } else {
            fast_ma
        };
        let prev_slow_ma = if candles.len() > self.slow_period {
            Self::calculate_ma(&candles[..candles.len() - 1], self.slow_period)?
        } else {
            slow_ma
        };

        // Golden cross: fast MA crosses above slow MA -> Buy signal
        // Death cross: fast MA crosses below slow MA -> Sell signal
        let was_below = prev_fast_ma < prev_slow_ma;
        let is_above = fast_ma > slow_ma;

        let side = if was_below && is_above {
            SignalSide::Buy
        } else if !was_below && !is_above {
            SignalSide::Sell
        } else {
            SignalSide::Hold
        };

        if side == SignalSide::Hold {
            return None;
        }

        // Signal strength based on how far apart the MAs are
        let ma_diff = (fast_ma - slow_ma).abs();
        let strength = (ma_diff / current_price).min(dec!(1.0)).max(dec!(0.0));

        Some(Signal {
            symbol: symbol.clone(),
            side,
            strength,
            timestamp: ctx.current_time,
        })
    }
}

#[async_trait]
impl Strategy for TrendFollowingStrategy {
    async fn generate_signals(&self, ctx: &StrategyContext) -> Vec<Signal> {
        let mut signals = Vec::new();

        for (symbol, candles) in &ctx.candles {
            if candles.len() < self.min_candles_required() {
                warn!(
                    "Insufficient candles for {}: need {}, have {}",
                    symbol,
                    self.min_candles_required(),
                    candles.len()
                );
                continue;
            }

            if let Some(signal) = self.generate_signal_for_symbol(symbol, candles, ctx) {
                signals.push(signal);
            }
        }

        signals
    }

    fn name(&self) -> &str {
        "trend_following"
    }

    fn min_candles_required(&self) -> usize {
        self.slow_period + 1
    }
}
