use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
    Modify, OpenApi,
};

use crate::handlers::{
    BacktestListQuery, BacktestResponse, BacktestStatusResponse, CreateBacktestRequest, MarketInfo,
    SymbolListQuery, TradesQuery,
};
use trading_shared::{BacktestRunSummary, EquityPointDto, SymbolInfo, SymbolListResult, TradeDto};

/// Error response schema used across all endpoints
/// Re-exported for use in handlers
#[derive(utoipa::ToSchema)]
pub struct ErrorResponse {
    /// Error code (e.g., "INVALID_REQUEST", "NOT_FOUND", "RATE_LIMIT_EXCEEDED")
    #[schema(example = "INVALID_REQUEST")]
    pub code: String,
    /// Human-readable error message
    #[schema(example = "Invalid market parameter")]
    pub message: String,
    /// Request ID for tracing (from X-Request-ID header)
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub request_id: Option<String>,
}

/// OpenAPI documentation for Trading Platform API
#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::list_markets,
        crate::handlers::list_symbols,
        crate::handlers::create_backtest,
        crate::handlers::list_backtests,
        crate::handlers::get_backtest,
        crate::handlers::get_backtest_trades,
        crate::handlers::get_backtest_equity,
        crate::handlers::get_report,
        crate::handlers::metrics,
    ),
    components(schemas(
        // Request/Response DTOs
        CreateBacktestRequest,
        BacktestResponse,
        BacktestStatusResponse,
        MarketInfo,
        SymbolListQuery,
        SymbolListResult,
        SymbolInfo,
        BacktestListQuery,
        BacktestRunSummary,
        TradesQuery,
        TradeDto,
        EquityPointDto,
        ErrorResponse,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "Health", description = "Health check and monitoring endpoints"),
        (name = "Market Data", description = "Market and symbol information endpoints"),
        (name = "Backtests", description = "Backtest management endpoints"),
        (name = "Reports", description = "Backtest report endpoints"),
    ),
    info(
        title = "Trading Platform API",
        version = "0.1.0",
        description = "RESTful API for managing trading backtests, market data, and reports.\n\n## Authentication\n\nMost endpoints require API key authentication via the `X-API-Key` header.\n\n## Rate Limiting\n\nAPI requests are rate-limited per API key. Rate limit headers are included in responses.\n\n## Request IDs\n\nAll requests receive a unique `X-Request-ID` header for tracing and debugging."
    ),
    servers(
        (url = "/", description = "Default server")
    )
)]
pub struct ApiDoc;

/// Security scheme modifier to add API Key authentication
struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "ApiKeyAuth",
                SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-API-Key"))),
            );
        }
    }
}
