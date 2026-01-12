use crate::guard::{DrawdownGuard, GuardResult};
use crate::sizing::PositionSizer;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use trading_core::{Portfolio, RiskRules, Symbol};

pub struct RiskManager {
    rules: RiskRules,
    sizer: PositionSizer,
    guard: DrawdownGuard,
}

impl RiskManager {
    pub fn new(rules: RiskRules, initial_capital: Decimal) -> Self {
        let sizer = PositionSizer::new(rules.clone());
        let guard = DrawdownGuard::new(rules.clone(), initial_capital);
        Self {
            rules,
            sizer,
            guard,
        }
    }

    pub fn check_position_limit(&self, current_positions: usize) -> bool {
        current_positions < self.rules.max_positions as usize
    }

    pub fn calculate_position_size(
        &self,
        symbol: &Symbol,
        entry_price: Decimal,
        stop_loss_price: Decimal,
        portfolio_value: Decimal,
        atr: Option<Decimal>,
    ) -> Decimal {
        self.sizer
            .calculate_size(symbol, entry_price, stop_loss_price, portfolio_value, atr)
    }

    pub fn check_guard(
        &mut self,
        portfolio: &Portfolio,
        current_time: DateTime<Utc>,
    ) -> GuardResult {
        self.guard.check(portfolio, current_time)
    }

    pub fn current_drawdown(&self, current_equity: Decimal) -> Decimal {
        self.guard.current_drawdown(current_equity)
    }

    pub fn rules(&self) -> &RiskRules {
        &self.rules
    }
}
