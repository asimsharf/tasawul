use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;
use figment::{
    providers::{Format, Toml},
    Figment,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Market {
    US,
    TADAWUL,
}

impl Market {
    pub fn as_str(&self) -> &'static str {
        match self {
            Market::US => "US",
            Market::TADAWUL => "TADAWUL",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "US" => Some(Market::US),
            "TADAWUL" => Some(Market::TADAWUL),
            _ => None,
        }
    }
}

impl FromStr for Market {
    type Err = MarketError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "US" => Ok(Market::US),
            "TADAWUL" => Ok(Market::TADAWUL),
            _ => Err(MarketError::InvalidMarket(s.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingSession {
    pub open: NaiveTime,
    pub close: NaiveTime,
}

impl TradingSession {
    pub fn new(open: NaiveTime, close: NaiveTime) -> Self {
        Self { open, close }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketConfig {
    pub market: Market,
    pub timezone: String,
    pub sessions: Vec<TradingSession>,
    pub tick_size: rust_decimal::Decimal,
    pub min_order_size: rust_decimal::Decimal,
    pub max_order_size: Option<rust_decimal::Decimal>,
    pub max_positions: Option<u32>,
    pub holidays: HashSet<chrono::NaiveDate>,
}

#[derive(Debug, Deserialize)]
struct HolidaysConfig {
    holidays: Vec<String>,
}

impl MarketConfig {
    /// Load holidays from TOML file if it exists
    fn load_holidays_from_config<P: AsRef<Path>>(config_path: P) -> HashSet<NaiveDate> {
        let mut holidays = HashSet::new();

        let config = Figment::new().merge(Toml::file(config_path.as_ref()));
        if let Ok(holidays_cfg) = config.extract::<HolidaysConfig>() {
            for date_str in holidays_cfg.holidays {
                if let Ok(date) = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                    holidays.insert(date);
                }
            }
        }

        holidays
    }

    pub fn us() -> Self {
        use chrono::NaiveTime;
        use rust_decimal_macros::dec;

        // Try to load from config file, fallback to hardcoded
        let mut holidays = Self::load_holidays_from_config("config/holidays_us.toml");

        // Fallback to hardcoded if config file doesn't exist or is empty
        if holidays.is_empty() {
            holidays.insert(chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap());
            holidays.insert(chrono::NaiveDate::from_ymd_opt(2024, 7, 4).unwrap());
            holidays.insert(chrono::NaiveDate::from_ymd_opt(2024, 12, 25).unwrap());
        }

        Self {
            market: Market::US,
            timezone: "America/New_York".to_string(),
            sessions: vec![TradingSession::new(
                NaiveTime::from_hms_opt(9, 30, 0).unwrap(),
                NaiveTime::from_hms_opt(16, 0, 0).unwrap(),
            )],
            tick_size: dec!(0.01),
            min_order_size: dec!(1),
            max_order_size: None,
            max_positions: None,
            holidays,
        }
    }

    pub fn tadawul() -> Self {
        use chrono::NaiveTime;
        use rust_decimal_macros::dec;

        // Try to load from config file, fallback to hardcoded
        let mut holidays = Self::load_holidays_from_config("config/holidays_tadawul.toml");

        // Fallback to hardcoded if config file doesn't exist or is empty
        if holidays.is_empty() {
            holidays.insert(chrono::NaiveDate::from_ymd_opt(2024, 2, 22).unwrap());
            holidays.insert(chrono::NaiveDate::from_ymd_opt(2024, 6, 16).unwrap());
        }

        Self {
            market: Market::TADAWUL,
            timezone: "Asia/Riyadh".to_string(),
            sessions: vec![TradingSession::new(
                NaiveTime::from_hms_opt(10, 0, 0).unwrap(),
                NaiveTime::from_hms_opt(15, 0, 0).unwrap(),
            )],
            tick_size: dec!(0.01),
            min_order_size: dec!(1),
            max_order_size: None,
            max_positions: None,
            holidays,
        }
    }

    pub fn is_trading_day(&self, date: chrono::NaiveDate) -> bool {
        // Check if it's a weekend (market-specific)
        let weekday = date.weekday();
        let is_weekend = match self.market {
            Market::US => weekday == chrono::Weekday::Sat || weekday == chrono::Weekday::Sun,
            Market::TADAWUL => weekday == chrono::Weekday::Fri || weekday == chrono::Weekday::Sat,
        };

        !is_weekend && !self.holidays.contains(&date)
    }

    /// Get the timezone for this market
    pub fn get_timezone(&self) -> Result<Tz, MarketError> {
        self.timezone
            .parse::<Tz>()
            .map_err(|_| MarketError::InvalidTimezone(self.timezone.clone()))
    }

    /// Check if a session is open at the given timestamp (timezone-aware)
    /// Converts UTC timestamp to market timezone and checks if within trading hours
    pub fn is_session_open(&self, timestamp: DateTime<Utc>) -> bool {
        if self.sessions.is_empty() {
            return false;
        }

        // Convert UTC to market timezone
        let tz = match self.get_timezone() {
            Ok(tz) => tz,
            Err(_) => return false, // Invalid timezone
        };

        let market_time = timestamp.with_timezone(&tz);
        let date = market_time.date_naive();

        if !self.is_trading_day(date) {
            return false;
        }

        let time = market_time.time();
        self.sessions
            .iter()
            .any(|session| time >= session.open && time <= session.close)
    }

    /// Get the next session open time after the given timestamp
    /// Converts UTC to market timezone, finds next session, returns as UTC
    pub fn next_session_open(&self, timestamp: DateTime<Utc>) -> Option<DateTime<Utc>> {
        if self.sessions.is_empty() {
            return None;
        }

        // Convert UTC to market timezone
        let tz = self.get_timezone().ok()?;
        let market_time = timestamp.with_timezone(&tz);
        let date = market_time.date_naive();
        let time = market_time.time();

        // Check if there's a session later today
        for session in &self.sessions {
            if time < session.open && self.is_trading_day(date) {
                let dt = date.and_time(session.open);
                let market_dt = tz.from_local_datetime(&dt).single()?;
                return Some(market_dt.with_timezone(&Utc));
            }
        }

        // Otherwise, find next trading day's first session
        let mut current_date = date;
        let first_session = self.sessions.first()?;
        loop {
            current_date = current_date.succ_opt()?;
            if self.is_trading_day(current_date) {
                let dt = current_date.and_time(first_session.open);
                let market_dt = tz.from_local_datetime(&dt).single()?;
                return Some(market_dt.with_timezone(&Utc));
            }
        }
    }
}

#[derive(Debug, Error)]
pub enum MarketError {
    #[error("Invalid market: {0}")]
    InvalidMarket(String),
    #[error("Invalid timezone: {0}")]
    InvalidTimezone(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    #[test]
    fn test_us_market_weekend() {
        let config = MarketConfig::us();
        // Saturday
        let sat = chrono::NaiveDate::from_ymd_opt(2024, 1, 6).unwrap();
        assert!(!config.is_trading_day(sat));
        // Sunday
        let sun = chrono::NaiveDate::from_ymd_opt(2024, 1, 7).unwrap();
        assert!(!config.is_trading_day(sun));
        // Monday
        let mon = chrono::NaiveDate::from_ymd_opt(2024, 1, 8).unwrap();
        assert!(config.is_trading_day(mon));
    }

    #[test]
    fn test_tadawul_market_weekend() {
        let config = MarketConfig::tadawul();
        // Friday
        let fri = chrono::NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();
        assert!(!config.is_trading_day(fri));
        // Saturday
        let sat = chrono::NaiveDate::from_ymd_opt(2024, 1, 6).unwrap();
        assert!(!config.is_trading_day(sat));
        // Sunday
        let sun = chrono::NaiveDate::from_ymd_opt(2024, 1, 7).unwrap();
        assert!(config.is_trading_day(sun));
    }

    #[test]
    fn test_holidays() {
        let config = MarketConfig::us();
        let new_year = chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        assert!(!config.is_trading_day(new_year));
    }

    #[test]
    fn test_us_session_open_during_trading_hours() {
        let config = MarketConfig::us();
        let tz = config.get_timezone().unwrap();

        // Test: 2024-01-15 14:30 ET (Monday, during trading hours)
        let monday_et = tz.with_ymd_and_hms(2024, 1, 15, 14, 30, 0).unwrap();
        let timestamp = monday_et.with_timezone(&Utc);

        assert!(
            config.is_session_open(timestamp),
            "US market should be open at 14:30 ET on a trading day"
        );
    }

    #[test]
    fn test_us_dst_handling() {
        let config = MarketConfig::us();
        let tz = config.get_timezone().unwrap();

        // Test during EST (winter, UTC-5)
        let winter_et = tz.with_ymd_and_hms(2024, 1, 8, 16, 0, 0).unwrap();
        let winter_utc = winter_et.with_timezone(&Utc);
        // 16:00 EST = 21:00 UTC
        assert_eq!(winter_utc.hour(), 21, "EST should be UTC-5");

        // Test during EDT (summer, UTC-4)
        let summer_et = tz.with_ymd_and_hms(2024, 7, 8, 16, 0, 0).unwrap();
        let summer_utc = summer_et.with_timezone(&Utc);
        // 16:00 EDT = 20:00 UTC
        assert_eq!(summer_utc.hour(), 20, "EDT should be UTC-4");
    }

    #[test]
    fn test_tadawul_session_open_timezone() {
        let config = MarketConfig::tadawul();
        let tz = config.get_timezone().unwrap();

        // Test a Sunday at 12:00 PM AST (should be open)
        let sunday_ast = tz.with_ymd_and_hms(2024, 1, 7, 12, 0, 0).unwrap();
        let sunday_utc = sunday_ast.with_timezone(&Utc);
        assert!(
            config.is_session_open(sunday_utc),
            "Tadawul should be open on Sunday at 12:00 AST"
        );

        // Test a Friday at 12:00 PM AST (weekend, should be closed)
        let friday_ast = tz.with_ymd_and_hms(2024, 1, 5, 12, 0, 0).unwrap();
        let friday_utc = friday_ast.with_timezone(&Utc);
        assert!(
            !config.is_session_open(friday_utc),
            "Tadawul should be closed on Friday"
        );
    }

    #[test]
    fn test_us_session_closed_before_market_open() {
        let config = MarketConfig::us();

        // Test: 2024-01-15 08:00 ET (Monday, before market open)
        // 08:00 ET = 13:00 UTC (EST, UTC-5)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 13, 0, 0).unwrap();

        assert!(
            !config.is_session_open(timestamp),
            "US market should be closed at 08:00 ET"
        );
    }

    #[test]
    fn test_us_session_closed_after_market_close() {
        let config = MarketConfig::us();

        // Test: 2024-01-15 17:00 ET (Monday, after market close)
        // 17:00 ET = 22:00 UTC (EST, UTC-5)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 22, 0, 0).unwrap();

        assert!(
            !config.is_session_open(timestamp),
            "US market should be closed at 17:00 ET"
        );
    }

    #[test]
    fn test_us_session_closed_weekend() {
        let config = MarketConfig::us();

        // Test: 2024-01-13 14:30 ET (Saturday, weekend)
        // 14:30 ET = 19:30 UTC (EST, UTC-5)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 13, 19, 30, 0).unwrap();

        assert!(
            !config.is_session_open(timestamp),
            "US market should be closed on Saturday"
        );
    }

    #[test]
    fn test_tadawul_session_open_during_trading_hours() {
        let config = MarketConfig::tadawul();

        // Test: 2024-01-15 12:00 AST (Monday, during trading hours)
        // 12:00 AST = 09:00 UTC (AST is UTC+3)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 9, 0, 0).unwrap();

        assert!(
            config.is_session_open(timestamp),
            "Tadawul market should be open at 12:00 AST on a trading day"
        );
    }

    #[test]
    fn test_tadawul_session_closed_before_market_open() {
        let config = MarketConfig::tadawul();

        // Test: 2024-01-15 08:00 AST (Monday, before market open)
        // 08:00 AST = 05:00 UTC (AST is UTC+3)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 5, 0, 0).unwrap();

        assert!(
            !config.is_session_open(timestamp),
            "Tadawul market should be closed at 08:00 AST"
        );
    }

    #[test]
    fn test_tadawul_session_closed_after_market_close() {
        let config = MarketConfig::tadawul();

        // Test: 2024-01-15 16:00 AST (Monday, after market close)
        // 16:00 AST = 13:00 UTC (AST is UTC+3)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 13, 0, 0).unwrap();

        assert!(
            !config.is_session_open(timestamp),
            "Tadawul market should be closed at 16:00 AST"
        );
    }

    #[test]
    fn test_tadawul_session_closed_friday() {
        let config = MarketConfig::tadawul();

        // Test: 2024-01-12 12:00 AST (Friday, weekend in Saudi)
        // 12:00 AST = 09:00 UTC (AST is UTC+3)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 12, 9, 0, 0).unwrap();

        assert!(
            !config.is_session_open(timestamp),
            "Tadawul market should be closed on Friday"
        );
    }

    #[test]
    fn test_tadawul_session_closed_saturday() {
        let config = MarketConfig::tadawul();

        // Test: 2024-01-13 12:00 AST (Saturday, weekend in Saudi)
        // 12:00 AST = 09:00 UTC (AST is UTC+3)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 13, 9, 0, 0).unwrap();

        assert!(
            !config.is_session_open(timestamp),
            "Tadawul market should be closed on Saturday"
        );
    }

    #[test]
    fn test_us_next_session_open_same_day() {
        let config = MarketConfig::us();

        // Test: 2024-01-15 08:00 ET (Monday, before market open)
        // Next session should be 09:30 ET same day
        // 08:00 ET = 13:00 UTC, 09:30 ET = 14:30 UTC (EST, UTC-5)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 13, 0, 0).unwrap();
        let next_open = config.next_session_open(timestamp).unwrap();

        // Should be 09:30 ET same day = 14:30 UTC
        let expected = Utc.with_ymd_and_hms(2024, 1, 15, 14, 30, 0).unwrap();
        assert_eq!(
            next_open, expected,
            "Next session open should be 09:30 ET on same day"
        );
    }

    #[test]
    fn test_us_next_session_open_next_day() {
        let config = MarketConfig::us();

        // Test: 2024-01-15 17:00 ET (Monday, after market close)
        // Next session should be 09:30 ET next trading day (Tuesday)
        // 17:00 ET = 22:00 UTC (EST, UTC-5)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 22, 0, 0).unwrap();
        let next_open = config.next_session_open(timestamp).unwrap();

        // Should be 09:30 ET next day (Tuesday) = 14:30 UTC
        let expected = Utc.with_ymd_and_hms(2024, 1, 16, 14, 30, 0).unwrap();
        assert_eq!(
            next_open, expected,
            "Next session open should be 09:30 ET on next trading day"
        );
    }

    #[test]
    fn test_tadawul_next_session_open_same_day() {
        let config = MarketConfig::tadawul();

        // Test: 2024-01-15 08:00 AST (Monday, before market open)
        // Next session should be 10:00 AST same day
        // 08:00 AST = 05:00 UTC, 10:00 AST = 07:00 UTC (AST is UTC+3)
        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 5, 0, 0).unwrap();
        let next_open = config.next_session_open(timestamp).unwrap();

        // Should be 10:00 AST same day = 07:00 UTC
        let expected = Utc.with_ymd_and_hms(2024, 1, 15, 7, 0, 0).unwrap();
        assert_eq!(
            next_open, expected,
            "Next session open should be 10:00 AST on same day"
        );
    }
}
