pub mod indicators;
pub mod strategy;
pub mod trend;

pub use indicators::atr::ATR;
pub use strategy::{Signal, Strategy, StrategyContext};
pub use trend::TrendFollowingStrategy;
