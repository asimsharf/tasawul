use crate::market::Market;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Symbol {
    pub market: Market,
    pub ticker: String,
}

impl Symbol {
    pub fn new(market: Market, ticker: impl Into<String>) -> Self {
        Self {
            market,
            ticker: ticker.into(),
        }
    }

    pub fn as_str(&self) -> String {
        format!("{}:{}", self.market.as_str(), self.ticker)
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
