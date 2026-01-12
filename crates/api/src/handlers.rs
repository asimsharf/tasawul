use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, Json, Response},
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;
use tracing::{error, info};
use trading_backtest::{BacktestMetrics, BacktestReporter};
use trading_core::{Market, Symbol};
use trading_shared::{BacktestJob, BacktestRepository, BacktestRunFilters, JobQueue};
use uuid::Uuid;

#[derive(Serialize, utoipa::ToSchema)]
pub struct MarketInfo {
    pub market: String,
    pub name: String,
}

#[utoipa::path(
    get,
    path = "/markets",
    tag = "Market Data",
    responses(
        (status = 200, description = "List of markets", body = Vec<MarketInfo>),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    )
)]
pub async fn list_markets() -> Json<Vec<MarketInfo>> {
    Json(vec![
        MarketInfo {
            market: "US".to_string(),
            name: "United States".to_string(),
        },
        MarketInfo {
            market: "TADAWUL".to_string(),
            name: "Saudi Tadawul".to_string(),
        },
    ])
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct SymbolListQuery {
    pub market: String,
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
}

fn default_limit() -> u32 {
    50
}

#[utoipa::path(
    get,
    path = "/symbols",
    tag = "Market Data",
    params(
        ("market" = String, Query, description = "Market identifier (US or TADAWUL)"),
        ("search" = Option<String>, Query, description = "Optional search term to filter symbols"),
        ("limit" = u32, Query, description = "Maximum number of results (default: 50, max: 100)"),
        ("offset" = u32, Query, description = "Number of results to skip"),
    ),
    security(
        ("ApiKeyAuth" = [])
    ),
    responses(
        (status = 200, description = "List of symbols", body = SymbolListResult),
        (status = 400, description = "Invalid request parameters", body = ErrorResponse),
        (status = 401, description = "Unauthorized - missing or invalid API key", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    )
)]
pub async fn list_symbols(
    State(pool): State<Arc<PgPool>>,
    Query(params): Query<SymbolListQuery>,
) -> Result<Json<trading_shared::SymbolListResult>, StatusCode> {
    let market = params
        .market
        .parse::<Market>()
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let repo = BacktestRepository::new((*pool).clone());
    let result = repo
        .list_symbols(market, params.search, params.limit.min(100), params.offset)
        .await
        .map_err(|e| {
            error!("Failed to list symbols: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(result))
}

#[derive(Deserialize, Serialize, utoipa::ToSchema)]
pub struct CreateBacktestRequest {
    pub market: String,
    pub symbols: Vec<String>,
    pub start_date: String,
    pub end_date: String,
    pub strategy: String,
    pub initial_capital: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>, // Optional for backward compatibility
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BacktestResponse {
    pub id: Uuid,
    pub status: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<serde_json::Value>,
}

#[utoipa::path(
    post,
    path = "/backtests",
    tag = "Backtests",
    request_body = CreateBacktestRequest,
    security(
        ("ApiKeyAuth" = [])
    ),
    responses(
        (status = 202, description = "Backtest queued successfully", body = BacktestResponse),
        (status = 400, description = "Invalid request parameters", body = ErrorResponse),
        (status = 401, description = "Unauthorized - missing or invalid API key", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    )
)]
pub async fn create_backtest(
    State(pool): State<Arc<PgPool>>,
    State(queue): State<Arc<JobQueue>>,
    Json(req): Json<CreateBacktestRequest>,
) -> Result<Response, StatusCode> {
    // Validate and parse request
    let market = req
        .market
        .parse::<Market>()
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    if req.symbols.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let start_date = NaiveDate::parse_from_str(&req.start_date, "%Y-%m-%d")
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let start = DateTime::from_naive_utc_and_offset(
        start_date
            .and_hms_opt(0, 0, 0)
            .ok_or(StatusCode::BAD_REQUEST)?,
        Utc,
    );

    let end_date = NaiveDate::parse_from_str(&req.end_date, "%Y-%m-%d")
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let end = DateTime::from_naive_utc_and_offset(
        end_date
            .and_hms_opt(23, 59, 59)
            .ok_or(StatusCode::BAD_REQUEST)?,
        Utc,
    );

    if end <= start {
        return Err(StatusCode::BAD_REQUEST);
    }

    if req.initial_capital <= 0.0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let symbols: Vec<Symbol> = req
        .symbols
        .iter()
        .map(|s| Symbol::new(market, s.trim()))
        .collect();

    let initial_capital = rust_decimal::Decimal::from_f64_retain(req.initial_capital)
        .ok_or(StatusCode::BAD_REQUEST)?;

    // Create repository and backtest run record
    let repo = BacktestRepository::new((*pool).clone());
    let run_id = Uuid::new_v4();

    let request_payload = serde_json::to_value(&req).unwrap_or(serde_json::Value::Null);

    // Insert backtest run with status=queued
    repo.create_backtest_run(
        run_id,
        market,
        &req.strategy,
        &symbols,
        start,
        end,
        initial_capital,
        request_payload,
        req.organization_id.as_deref(),
    )
    .await
    .map_err(|e| {
        error!("Failed to create backtest run: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Update status to queued explicitly
    repo.update_backtest_status(run_id, "queued")
        .await
        .map_err(|e| {
            error!("Failed to update status to queued: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Create job and enqueue
    let job = BacktestJob::new(
        run_id,
        req.market.clone(),
        req.strategy.clone(),
        req.symbols.clone(),
        start.to_rfc3339(),
        end.to_rfc3339(),
        initial_capital.to_string(),
    );

    queue.enqueue(job).await.map_err(|e| {
        error!("Failed to enqueue job: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    info!("Backtest job {} queued successfully", run_id);

    let response = BacktestResponse {
        id: run_id,
        status: "queued".to_string(),
        message: format!(
            "Backtest queued successfully. Use GET /backtests/{} to check status.",
            run_id
        ),
        metrics: None,
    };

    let json_body =
        serde_json::to_string(&response).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Response::builder()
        .status(StatusCode::ACCEPTED)
        .header(header::CONTENT_TYPE, "application/json")
        .body(json_body.into())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?)
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BacktestStatusResponse {
    pub id: Uuid,
    pub status: String,
    pub market: String,
    pub strategy: String,
    pub symbols: Vec<String>,
    pub start_date: String,
    pub end_date: String,
    pub initial_capital: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_equity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_payload: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub attempts: i32,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
}

#[utoipa::path(
    get,
    path = "/backtests/{id}",
    tag = "Backtests",
    params(
        ("id" = Uuid, Path, description = "Backtest run ID"),
    ),
    security(
        ("ApiKeyAuth" = [])
    ),
    responses(
        (status = 200, description = "Backtest details", body = BacktestStatusResponse),
        (status = 401, description = "Unauthorized - missing or invalid API key", body = ErrorResponse),
        (status = 404, description = "Backtest not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    )
)]
pub async fn get_backtest(
    State(pool): State<Arc<PgPool>>,
    Path(id): Path<Uuid>,
) -> Result<Json<BacktestStatusResponse>, StatusCode> {
    let repo = BacktestRepository::new((*pool).clone());
    let run = repo
        .get_backtest_run(id)
        .await
        .map_err(|e| {
            error!("Failed to get backtest run: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(BacktestStatusResponse {
        id: run.id,
        status: run.status,
        market: run.market,
        strategy: run.strategy,
        symbols: run.symbols,
        start_date: run.start_date.to_rfc3339(),
        end_date: run.end_date.to_rfc3339(),
        initial_capital: run.initial_capital.to_string(),
        final_equity: run.final_equity.map(|e| e.to_string()),
        metrics: run.metrics,
        request_payload: run.request_payload,
        error_message: run.error_message,
        attempts: run.attempts,
        created_at: run.created_at.to_rfc3339(),
        completed_at: run.completed_at.map(|d| d.to_rfc3339()),
        started_at: run.started_at.map(|d| d.to_rfc3339()),
    }))
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct BacktestListQuery {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub market: Option<String>,
    #[serde(default)]
    pub start_date_from: Option<String>,
    #[serde(default)]
    pub start_date_to: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
}

#[utoipa::path(
    get,
    path = "/backtests",
    tag = "Backtests",
    params(
        ("status" = Option<String>, Query, description = "Filter by status (queued, running, completed, failed)"),
        ("market" = Option<String>, Query, description = "Filter by market (US or TADAWUL)"),
        ("start_date_from" = Option<String>, Query, description = "Filter runs starting from this date (RFC3339)"),
        ("start_date_to" = Option<String>, Query, description = "Filter runs starting until this date (RFC3339)"),
        ("limit" = u32, Query, description = "Maximum number of results (default: 50, max: 100)"),
        ("offset" = u32, Query, description = "Number of results to skip"),
    ),
    security(
        ("ApiKeyAuth" = [])
    ),
    responses(
        (status = 200, description = "List of backtest runs", body = Vec<BacktestRunSummary>),
        (status = 401, description = "Unauthorized - missing or invalid API key", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    )
)]
pub async fn list_backtests(
    State(pool): State<Arc<PgPool>>,
    Query(params): Query<BacktestListQuery>,
) -> Result<Json<Vec<trading_shared::BacktestRunSummary>>, StatusCode> {
    let repo = BacktestRepository::new((*pool).clone());

    let market = params.market.and_then(|m| m.parse::<Market>().ok());

    let start_date_from = params.start_date_from.and_then(|s| {
        DateTime::parse_from_rfc3339(&s)
            .ok()
            .map(|dt| dt.with_timezone(&Utc))
    });

    let start_date_to = params.start_date_to.and_then(|s| {
        DateTime::parse_from_rfc3339(&s)
            .ok()
            .map(|dt| dt.with_timezone(&Utc))
    });

    let filters = BacktestRunFilters {
        status: params.status,
        market,
        start_date_from,
        start_date_to,
    };

    let runs = repo
        .list_backtest_runs(filters, params.limit.min(100), params.offset)
        .await
        .map_err(|e| {
            error!("Failed to list backtests: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(runs))
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct TradesQuery {
    #[serde(default = "default_limit")]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
}

#[utoipa::path(
    get,
    path = "/backtests/{id}/trades",
    tag = "Backtests",
    params(
        ("id" = Uuid, Path, description = "Backtest run ID"),
        ("limit" = u32, Query, description = "Maximum number of results (default: 50, max: 1000)"),
        ("offset" = u32, Query, description = "Number of results to skip"),
    ),
    security(
        ("ApiKeyAuth" = [])
    ),
    responses(
        (status = 200, description = "List of trades", body = Vec<TradeDto>),
        (status = 401, description = "Unauthorized - missing or invalid API key", body = ErrorResponse),
        (status = 404, description = "Backtest not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    )
)]
pub async fn get_backtest_trades(
    State(pool): State<Arc<PgPool>>,
    Path(id): Path<Uuid>,
    Query(params): Query<TradesQuery>,
) -> Result<Json<Vec<trading_shared::TradeDto>>, StatusCode> {
    let repo = BacktestRepository::new((*pool).clone());

    // Verify run exists
    let _run = repo
        .get_backtest_run(id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let trades = repo
        .get_trades_paginated(id, params.limit.min(1000), params.offset)
        .await
        .map_err(|e| {
            error!("Failed to get trades: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(trades))
}

#[utoipa::path(
    get,
    path = "/backtests/{id}/equity",
    tag = "Backtests",
    params(
        ("id" = Uuid, Path, description = "Backtest run ID"),
    ),
    security(
        ("ApiKeyAuth" = [])
    ),
    responses(
        (status = 200, description = "Equity curve data", body = Vec<EquityPointDto>),
        (status = 401, description = "Unauthorized - missing or invalid API key", body = ErrorResponse),
        (status = 404, description = "Backtest not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    )
)]
pub async fn get_backtest_equity(
    State(pool): State<Arc<PgPool>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<trading_shared::EquityPointDto>>, StatusCode> {
    let repo = BacktestRepository::new((*pool).clone());

    // Verify run exists
    let _run = repo
        .get_backtest_run(id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let equity_curve = repo.get_equity_curve_detailed(id).await.map_err(|e| {
        error!("Failed to get equity curve: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(equity_curve))
}

#[utoipa::path(
    get,
    path = "/reports/{id}",
    tag = "Reports",
    params(
        ("id" = Uuid, Path, description = "Backtest run ID"),
    ),
    security(
        ("ApiKeyAuth" = [])
    ),
    responses(
        (status = 200, description = "HTML report", content_type = "text/html"),
        (status = 400, description = "Backtest not completed yet", body = ErrorResponse),
        (status = 401, description = "Unauthorized - missing or invalid API key", body = ErrorResponse),
        (status = 404, description = "Backtest not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    )
)]
pub async fn get_report(
    State(pool): State<Arc<PgPool>>,
    Path(id): Path<Uuid>,
) -> Result<Html<String>, StatusCode> {
    let repo = BacktestRepository::new((*pool).clone());
    let run = repo
        .get_backtest_run(id)
        .await
        .map_err(|e| {
            error!("Failed to get backtest run: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    if run.status != "completed" {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Generate HTML report from stored metrics, equity curve, and trades
    let metrics: BacktestMetrics = if let Some(metrics_json) = run.metrics {
        serde_json::from_value(metrics_json).map_err(|e| {
            error!("Failed to parse metrics: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
    } else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    };

    // Load equity curve and trades for enhanced report (optional, for future enhancements)
    let _equity_curve = repo.get_equity_curve(id).await.ok();
    let _trades = repo.get_trades(id).await.ok();

    // Generate HTML report (currently uses metrics only, but can be enhanced with equity curve chart)
    let html = BacktestReporter::generate_html_string(&metrics);
    Ok(Html(html))
}

#[utoipa::path(
    get,
    path = "/metrics",
    tag = "Health",
    responses(
        (status = 200, description = "Prometheus metrics", content_type = "text/plain"),
    )
)]
pub async fn metrics() -> String {
    use prometheus::{Encoder, TextEncoder};

    let encoder = TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}
