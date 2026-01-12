use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskRules {
    /// Risk per trade as fraction of portfolio (e.g., 0.005 = 0.5%)
    pub risk_per_trade: Decimal,
    /// Maximum number of positions
    pub max_positions: u32,
    /// Maximum daily loss as fraction of portfolio
    pub max_daily_loss: Option<Decimal>,
    /// Maximum drawdown as fraction of portfolio (triggers halt)
    pub max_drawdown: Option<Decimal>,
    /// Stop loss as fraction of entry price (e.g., 0.02 = 2%)
    pub stop_loss_pct: Option<Decimal>,
    /// Take profit as fraction of entry price
    pub take_profit_pct: Option<Decimal>,
    /// Use ATR-based position sizing
    pub use_atr_sizing: bool,
    /// ATR multiplier for position sizing
    pub atr_multiplier: Decimal,
}

use rust_decimal_macros::dec;

impl Default for RiskRules {
    fn default() -> Self {
        Self {
            risk_per_trade: dec!(0.005), // 0.5%
            max_positions: 10,
            max_daily_loss: Some(dec!(0.02)),  // 2%
            max_drawdown: Some(dec!(0.20)),    // 20%
            stop_loss_pct: Some(dec!(0.02)),   // 2%
            take_profit_pct: Some(dec!(0.04)), // 4%
            use_atr_sizing: true,
            atr_multiplier: dec!(2.0),
        }
    }
}

impl RiskRules {
    pub fn validate(&self) -> Result<(), String> {
        let one = dec!(1.0);
        if self.risk_per_trade <= Decimal::ZERO || self.risk_per_trade > one {
            return Err("risk_per_trade must be between 0 and 1".to_string());
        }
        if let Some(max_loss) = self.max_daily_loss {
            if max_loss <= Decimal::ZERO || max_loss > one {
                return Err("max_daily_loss must be between 0 and 1".to_string());
            }
        }
        if let Some(max_dd) = self.max_drawdown {
            if max_dd <= Decimal::ZERO || max_dd > one {
                return Err("max_drawdown must be between 0 and 1".to_string());
            }
        }
        Ok(())
    }
}
