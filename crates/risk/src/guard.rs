use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use trading_core::{Portfolio, RiskRules};

pub struct DrawdownGuard {
    rules: RiskRules,
    peak_equity: Decimal,
    daily_start_equity: Decimal,
    daily_start_date: chrono::NaiveDate,
    equity_history: Vec<(DateTime<Utc>, Decimal)>,
}

impl DrawdownGuard {
    pub fn new(rules: RiskRules, initial_equity: Decimal) -> Self {
        Self {
            rules,
            peak_equity: initial_equity,
            daily_start_equity: initial_equity,
            daily_start_date: Utc::now().date_naive(),
            equity_history: vec![(Utc::now(), initial_equity)],
        }
    }

    pub fn check(&mut self, portfolio: &Portfolio, current_time: DateTime<Utc>) -> GuardResult {
        let equity = portfolio.equity;
        let current_date = current_time.date_naive();

        // Reset daily tracking if new day
        if current_date != self.daily_start_date {
            self.daily_start_equity = equity;
            self.daily_start_date = current_date;
        }

        // Update peak equity
        if equity > self.peak_equity {
            self.peak_equity = equity;
        }

        // Check daily loss limit
        if let Some(max_daily_loss) = self.rules.max_daily_loss {
            let daily_loss = (self.daily_start_equity - equity) / self.daily_start_equity;
            if daily_loss > max_daily_loss {
                return GuardResult::Halted(format!(
                    "Daily loss limit exceeded: {:.2}% (limit: {:.2}%)",
                    daily_loss * dec!(100),
                    max_daily_loss * dec!(100)
                ));
            }
        }

        // Check maximum drawdown
        if let Some(max_drawdown) = self.rules.max_drawdown {
            let current_drawdown = (self.peak_equity - equity) / self.peak_equity;
            if current_drawdown > max_drawdown {
                return GuardResult::Halted(format!(
                    "Maximum drawdown exceeded: {:.2}% (limit: {:.2}%)",
                    current_drawdown * dec!(100),
                    max_drawdown * dec!(100)
                ));
            }
        }

        self.equity_history.push((current_time, equity));
        GuardResult::Ok
    }

    pub fn current_drawdown(&self, current_equity: Decimal) -> Decimal {
        if self.peak_equity > Decimal::ZERO {
            (self.peak_equity - current_equity) / self.peak_equity
        } else {
            Decimal::ZERO
        }
    }
}

#[derive(Debug, Clone)]
pub enum GuardResult {
    Ok,
    Halted(String),
}

use rust_decimal_macros::dec;
