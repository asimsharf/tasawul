use serde::{Deserialize, Serialize};
use std::fmt;

/// Stable error codes for API responses
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    // Authentication errors
    AuthInvalidApiKey,
    AuthRateLimited,
    AuthForbidden,
    AuthUnauthorized,
    AuthApiKeyNotFound,
    AuthApiKeyInactive,

    // Validation errors
    ValidationError,
    ValidationRequired,
    ValidationInvalidDate,
    ValidationInvalidDateRange,
    ValidationInvalidMarket,
    ValidationInvalidSymbol,
    ValidationInvalidCapital,
    ValidationEmptySymbols,
    ValidationInvalidStrategy,

    // Backtest errors
    BacktestNotFound,
    BacktestInvalidRequest,
    BacktestInvalidMarket,
    BacktestCreationFailed,
    BacktestAlreadyRunning,
    BacktestQueueFailed,

    // System errors
    InternalError,
    DatabaseError,
    RedisError,
    ServiceUnavailable,
    BadRequest,

    // Resource errors
    MarketNotFound,
    MarketUnsupported,
    SymbolNotFound,
    SymbolNoData,
    ReportNotFound,
    ReportGenerationFailed,
    TradesNotFound,
    TradesFetchFailed,
    EquityNotFound,
    EquityFetchFailed,
}

impl ErrorCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ErrorCode::AuthInvalidApiKey => "AUTH_INVALID_API_KEY",
            ErrorCode::AuthRateLimited => "AUTH_RATE_LIMITED",
            ErrorCode::AuthForbidden => "AUTH_FORBIDDEN",
            ErrorCode::AuthUnauthorized => "AUTH_UNAUTHORIZED",
            ErrorCode::AuthApiKeyNotFound => "AUTH_API_KEY_NOT_FOUND",
            ErrorCode::AuthApiKeyInactive => "AUTH_API_KEY_INACTIVE",
            ErrorCode::ValidationError => "VALIDATION_ERROR",
            ErrorCode::ValidationRequired => "VALIDATION_REQUIRED",
            ErrorCode::ValidationInvalidDate => "VALIDATION_INVALID_DATE",
            ErrorCode::ValidationInvalidDateRange => "VALIDATION_INVALID_DATE_RANGE",
            ErrorCode::ValidationInvalidMarket => "VALIDATION_INVALID_MARKET",
            ErrorCode::ValidationInvalidSymbol => "VALIDATION_INVALID_SYMBOL",
            ErrorCode::ValidationInvalidCapital => "VALIDATION_INVALID_CAPITAL",
            ErrorCode::ValidationEmptySymbols => "VALIDATION_EMPTY_SYMBOLS",
            ErrorCode::ValidationInvalidStrategy => "VALIDATION_INVALID_STRATEGY",
            ErrorCode::BacktestNotFound => "BACKTEST_NOT_FOUND",
            ErrorCode::BacktestInvalidRequest => "BACKTEST_INVALID_REQUEST",
            ErrorCode::BacktestInvalidMarket => "BACKTEST_INVALID_MARKET",
            ErrorCode::BacktestCreationFailed => "BACKTEST_CREATION_FAILED",
            ErrorCode::BacktestAlreadyRunning => "BACKTEST_ALREADY_RUNNING",
            ErrorCode::BacktestQueueFailed => "BACKTEST_QUEUE_FAILED",
            ErrorCode::InternalError => "INTERNAL_ERROR",
            ErrorCode::DatabaseError => "DATABASE_ERROR",
            ErrorCode::RedisError => "REDIS_ERROR",
            ErrorCode::ServiceUnavailable => "SERVICE_UNAVAILABLE",
            ErrorCode::BadRequest => "BAD_REQUEST",
            ErrorCode::MarketNotFound => "MARKET_NOT_FOUND",
            ErrorCode::MarketUnsupported => "MARKET_UNSUPPORTED",
            ErrorCode::SymbolNotFound => "SYMBOL_NOT_FOUND",
            ErrorCode::SymbolNoData => "SYMBOL_NO_DATA",
            ErrorCode::ReportNotFound => "REPORT_NOT_FOUND",
            ErrorCode::ReportGenerationFailed => "REPORT_GENERATION_FAILED",
            ErrorCode::TradesNotFound => "TRADES_NOT_FOUND",
            ErrorCode::TradesFetchFailed => "TRADES_FETCH_FAILED",
            ErrorCode::EquityNotFound => "EQUITY_NOT_FOUND",
            ErrorCode::EquityFetchFailed => "EQUITY_FETCH_FAILED",
        }
    }

    /// Get the i18n key for this error code
    pub fn i18n_key(&self) -> &'static str {
        match self {
            ErrorCode::AuthInvalidApiKey => "auth.invalid_api_key",
            ErrorCode::AuthRateLimited => "auth.rate_limited",
            ErrorCode::AuthForbidden => "auth.forbidden",
            ErrorCode::AuthUnauthorized => "auth.unauthorized",
            ErrorCode::AuthApiKeyNotFound => "auth.api_key_not_found",
            ErrorCode::AuthApiKeyInactive => "auth.api_key_inactive",
            ErrorCode::ValidationError => "validation.required",
            ErrorCode::ValidationRequired => "validation.required",
            ErrorCode::ValidationInvalidDate => "validation.invalid_date",
            ErrorCode::ValidationInvalidDateRange => "validation.invalid_date_range",
            ErrorCode::ValidationInvalidMarket => "validation.invalid_market",
            ErrorCode::ValidationInvalidSymbol => "validation.invalid_symbol",
            ErrorCode::ValidationInvalidCapital => "validation.invalid_capital",
            ErrorCode::ValidationEmptySymbols => "validation.empty_symbols",
            ErrorCode::ValidationInvalidStrategy => "validation.invalid_strategy",
            ErrorCode::BacktestNotFound => "backtest.not_found",
            ErrorCode::BacktestInvalidRequest => "backtest.invalid_request",
            ErrorCode::BacktestInvalidMarket => "backtest.invalid_market",
            ErrorCode::BacktestCreationFailed => "backtest.creation_failed",
            ErrorCode::BacktestAlreadyRunning => "backtest.already_running",
            ErrorCode::BacktestQueueFailed => "backtest.queue_failed",
            ErrorCode::InternalError => "system.internal_error",
            ErrorCode::DatabaseError => "system.database_error",
            ErrorCode::RedisError => "system.redis_error",
            ErrorCode::ServiceUnavailable => "system.service_unavailable",
            ErrorCode::BadRequest => "system.bad_request",
            ErrorCode::MarketNotFound => "market.not_found",
            ErrorCode::MarketUnsupported => "market.unsupported",
            ErrorCode::SymbolNotFound => "symbol.not_found",
            ErrorCode::SymbolNoData => "symbol.no_data",
            ErrorCode::ReportNotFound => "report.not_found",
            ErrorCode::ReportGenerationFailed => "report.generation_failed",
            ErrorCode::TradesNotFound => "trades.not_found",
            ErrorCode::TradesFetchFailed => "trades.fetch_failed",
            ErrorCode::EquityNotFound => "equity.not_found",
            ErrorCode::EquityFetchFailed => "equity.fetch_failed",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Unified API error type
#[derive(Debug)]
pub enum ApiError {
    // Authentication errors
    InvalidApiKey,
    RateLimited,
    Forbidden,
    Unauthorized,
    ApiKeyNotFound,
    ApiKeyInactive,

    // Validation errors
    Validation {
        code: ErrorCode,
        fields: Option<serde_json::Value>,
    },

    // Resource errors
    NotFound(ErrorCode),
    BadRequest(ErrorCode),

    // System errors
    Database(String),
    Redis(String),
    Internal(String),
}

impl ApiError {
    pub fn error_code(&self) -> ErrorCode {
        match self {
            ApiError::InvalidApiKey => ErrorCode::AuthInvalidApiKey,
            ApiError::RateLimited => ErrorCode::AuthRateLimited,
            ApiError::Forbidden => ErrorCode::AuthForbidden,
            ApiError::Unauthorized => ErrorCode::AuthUnauthorized,
            ApiError::ApiKeyNotFound => ErrorCode::AuthApiKeyNotFound,
            ApiError::ApiKeyInactive => ErrorCode::AuthApiKeyInactive,
            ApiError::Validation { code, .. } => *code,
            ApiError::NotFound(code) => *code,
            ApiError::BadRequest(code) => *code,
            ApiError::Database(_) => ErrorCode::DatabaseError,
            ApiError::Redis(_) => ErrorCode::RedisError,
            ApiError::Internal(_) => ErrorCode::InternalError,
        }
    }

    pub fn http_status(&self) -> http::StatusCode {
        match self {
            ApiError::InvalidApiKey | ApiError::Unauthorized | ApiError::ApiKeyNotFound => {
                http::StatusCode::UNAUTHORIZED
            }
            ApiError::RateLimited => http::StatusCode::TOO_MANY_REQUESTS,
            ApiError::Forbidden | ApiError::ApiKeyInactive => http::StatusCode::FORBIDDEN,
            ApiError::Validation { .. } | ApiError::BadRequest(_) => http::StatusCode::BAD_REQUEST,
            ApiError::NotFound(_) => http::StatusCode::NOT_FOUND,
            ApiError::Database(_) | ApiError::Redis(_) | ApiError::Internal(_) => {
                http::StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error_code().as_str())
    }
}

impl std::error::Error for ApiError {}
