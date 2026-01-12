use chrono::NaiveDate;
use thiserror::Error;
use trading_core::{Market, MarketConfig};

pub struct Calendar {
    config: MarketConfig,
}

impl Calendar {
    pub fn new(config: MarketConfig) -> Self {
        Self { config }
    }

    pub fn is_trading_day(&self, date: NaiveDate) -> bool {
        self.config.is_trading_day(date)
    }

    pub fn next_trading_day(&self, date: NaiveDate) -> NaiveDate {
        let mut current = date;
        loop {
            current = current.succ_opt().unwrap_or(current);
            if self.is_trading_day(current) {
                return current;
            }
        }
    }

    pub fn prev_trading_day(&self, date: NaiveDate) -> Option<NaiveDate> {
        let mut current = date;
        loop {
            current = current.pred_opt()?;
            if self.is_trading_day(current) {
                return Some(current);
            }
        }
    }

    pub fn trading_days_between(&self, start: NaiveDate, end: NaiveDate) -> Vec<NaiveDate> {
        let mut days = Vec::new();
        let mut current = start;
        while current <= end {
            if self.is_trading_day(current) {
                days.push(current);
            }
            current = current.succ_opt().unwrap_or(end);
            if current > end {
                break;
            }
        }
        days
    }

    pub fn market(&self) -> Market {
        self.config.market
    }
}

#[derive(Debug, Error)]
pub enum CalendarError {
    #[error("Invalid date range")]
    InvalidRange,
}
