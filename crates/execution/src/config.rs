use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FillPolicy {
    /// Fill at next session open price
    NextOpen,
    /// Fill at current candle close
    Close,
    /// Fill at volume-weighted average price (future enhancement)
    VWAP,
}

impl Default for FillPolicy {
    fn default() -> Self {
        FillPolicy::NextOpen
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionConfig {
    /// Fill policy for orders placed outside session
    pub fill_policy: FillPolicy,
    /// Queue orders placed outside session instead of rejecting
    pub queue_out_of_session_orders: bool,
    /// Maximum participation rate as fraction of candle volume (e.g., 0.05 = 5%)
    pub max_participation_rate: Decimal,
    /// Base slippage in basis points (e.g., 10 = 0.1%)
    pub slippage_bps_base: u32,
    /// Volatility multiplier for dynamic slippage
    pub slippage_vol_multiplier: Decimal,
    /// Spread in basis points (e.g., 5 = 0.05%)
    pub spread_bps: u32,
    /// Allow partial fills
    pub allow_partial_fills: bool,
    /// Cancel remaining quantity at session close
    pub cancel_at_session_close: bool,
    /// Commission per share
    pub commission_per_share: Decimal,
    /// Minimum commission
    pub min_commission: Decimal,
    /// Tadawul-specific: daily price limit percent (e.g., 10.0 = 10%)
    pub tadawul_daily_limit_percent: Option<Decimal>,
    /// When limit up: allow buys to fill (false = block buys at limit)
    pub tadawul_limit_up_allow_buys: bool,
    /// When limit down: allow sells to fill (false = block sells at limit)
    pub tadawul_limit_down_allow_sells: bool,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            fill_policy: FillPolicy::NextOpen,
            queue_out_of_session_orders: true,
            max_participation_rate: dec!(0.05), // 5%
            slippage_bps_base: 10,              // 0.1%
            slippage_vol_multiplier: dec!(1.5),
            spread_bps: 5, // 0.05%
            allow_partial_fills: true,
            cancel_at_session_close: false,
            commission_per_share: dec!(0.005), // $0.005 per share
            min_commission: dec!(1.0),         // $1 minimum
            tadawul_daily_limit_percent: Some(dec!(10.0)), // 10% for Tadawul
            tadawul_limit_up_allow_buys: false, // Block buys at limit up
            tadawul_limit_down_allow_sells: false, // Block sells at limit down
        }
    }
}

impl ExecutionConfig {
    pub fn us() -> Self {
        Self {
            tadawul_daily_limit_percent: None, // US doesn't have daily limits
            ..Default::default()
        }
    }

    pub fn tadawul() -> Self {
        Self::default()
    }

    pub fn slippage_bps_base_decimal(&self) -> Decimal {
        Decimal::from(self.slippage_bps_base) / dec!(10000)
    }

    pub fn spread_bps_decimal(&self) -> Decimal {
        Decimal::from(self.spread_bps) / dec!(10000)
    }
}
