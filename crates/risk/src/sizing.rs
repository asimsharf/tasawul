use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use trading_core::{RiskRules, Symbol};

pub struct PositionSizer {
    rules: RiskRules,
}

impl PositionSizer {
    pub fn new(rules: RiskRules) -> Self {
        Self { rules }
    }

    /// Calculate position size based on risk rules
    pub fn calculate_size(
        &self,
        _symbol: &Symbol,
        entry_price: Decimal,
        stop_loss_price: Decimal,
        portfolio_value: Decimal,
        atr: Option<Decimal>,
    ) -> Decimal {
        if entry_price <= Decimal::ZERO || portfolio_value <= Decimal::ZERO {
            return dec!(0);
        }

        // Risk amount per trade
        let risk_amount = portfolio_value * self.rules.risk_per_trade;

        let position_size = if self.rules.use_atr_sizing && atr.is_some() {
            // ATR-based sizing
            let atr_value = atr.unwrap();
            if atr_value > dec!(0) {
                risk_amount / (atr_value * self.rules.atr_multiplier)
            } else {
                dec!(0)
            }
        } else {
            // Stop-loss based sizing
            let price_risk = (entry_price - stop_loss_price).abs();
            if price_risk > dec!(0) {
                risk_amount / price_risk
            } else {
                dec!(0)
            }
        };

        // Round down to whole shares
        position_size.floor().max(dec!(0))
    }

    /// Calculate stop loss price
    pub fn calculate_stop_loss(
        &self,
        entry_price: Decimal,
        side: trading_core::OrderSide,
    ) -> Option<Decimal> {
        self.rules.stop_loss_pct.map(|pct| {
            let stop_distance = entry_price * pct;
            match side {
                trading_core::OrderSide::Buy => entry_price - stop_distance,
                trading_core::OrderSide::Sell => entry_price + stop_distance,
            }
        })
    }

    /// Calculate take profit price
    pub fn calculate_take_profit(
        &self,
        entry_price: Decimal,
        side: trading_core::OrderSide,
    ) -> Option<Decimal> {
        self.rules.take_profit_pct.map(|pct| {
            let profit_distance = entry_price * pct;
            match side {
                trading_core::OrderSide::Buy => entry_price + profit_distance,
                trading_core::OrderSide::Sell => entry_price - profit_distance,
            }
        })
    }
}
