use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use std::sync::Arc;

pub mod auth;
pub mod error;
pub mod error_helpers;
pub mod handlers;
pub mod openapi;
pub mod rate_limit;

use auth::ApiKeyAuth;
use openapi::ApiDoc;
use rate_limit::RateLimiter;
use trading_shared::JobQueue;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
struct AppState {
    pool: Arc<PgPool>,
    queue: Arc<JobQueue>,
    auth: Arc<ApiKeyAuth>,
    rate_limiter: Arc<RateLimiter>,
}

impl axum::extract::FromRef<AppState> for Arc<PgPool> {
    fn from_ref(state: &AppState) -> Self {
        state.pool.clone()
    }
}

impl axum::extract::FromRef<AppState> for Arc<JobQueue> {
    fn from_ref(state: &AppState) -> Self {
        state.queue.clone()
    }
}

impl axum::extract::FromRef<AppState> for Arc<ApiKeyAuth> {
    fn from_ref(state: &AppState) -> Self {
        state.auth.clone()
    }
}

impl axum::extract::FromRef<AppState> for Arc<RateLimiter> {
    fn from_ref(state: &AppState) -> Self {
        state.rate_limiter.clone()
    }
}

pub async fn create_app(pool: Arc<PgPool>, redis_url: &str) -> anyhow::Result<Router> {
    // Initialize Redis connections
    let queue = Arc::new(JobQueue::new(redis_url).await?);
    let rate_limiter = Arc::new(
        RateLimiter::new(redis_url, 100, 60).await?, // 100 requests per 60 seconds
    );
    let auth = Arc::new(ApiKeyAuth::new(pool.clone()));

    // Check if docs should be public (default to true for development)
    // Explicitly set to true if not provided, to make Swagger accessible
    let docs_public = match std::env::var("DOCS_PUBLIC") {
        Ok(val) => val.parse::<bool>().unwrap_or(true),
        Err(_) => true, // Default to true for easier development
    };

    // Log the docs_public setting for debugging
    tracing::info!("Swagger docs public access: {}", docs_public);

    // Create app state first
    let app_state = AppState {
        pool: pool.clone(),
        queue: queue.clone(),
        auth: auth.clone(),
        rate_limiter: rate_limiter.clone(),
    };

    // Public routes (no auth)
    let public_routes = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/metrics", get(handlers::metrics));

    // Docs routes (public or protected based on env)
    let swagger_ui = SwaggerUi::new("/docs").url("/api-doc/openapi.json", ApiDoc::openapi());
    let docs_routes = if docs_public {
        Router::new().merge(swagger_ui)
    } else {
        Router::new()
            .merge(swagger_ui)
            .route_layer(middleware::from_fn_with_state(
                app_state.clone(),
                auth::auth_middleware,
            ))
    };

    // Protected routes (require auth + rate limiting)
    let protected_routes = Router::new()
        .route("/backtests", post(handlers::create_backtest))
        .route("/backtests", get(handlers::list_backtests))
        .route("/backtests/:id", get(handlers::get_backtest))
        .route("/backtests/:id/trades", get(handlers::get_backtest_trades))
        .route("/backtests/:id/equity", get(handlers::get_backtest_equity))
        .route("/reports/:id", get(handlers::get_report))
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            auth::auth_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            rate_limit::rate_limit_middleware,
        ));

    // Semi-public routes (rate limited but no auth required)
    // Note: /symbols now requires auth for consistency, but /markets can remain public
    let semi_public_routes = Router::new()
        .route("/markets", get(handlers::list_markets))
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            rate_limit::rate_limit_middleware,
        ));

    // Symbols endpoint requires auth (contains data access)
    let symbols_routes = Router::new()
        .route("/symbols", get(handlers::list_symbols))
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            auth::auth_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            rate_limit::rate_limit_middleware,
        ));

    let app = Router::new()
        .merge(public_routes)
        .merge(docs_routes)
        .merge(semi_public_routes)
        .merge(symbols_routes)
        .merge(protected_routes)
        // Add language extraction middleware (must be before tracing)
        .layer(axum::middleware::from_fn(error::language_middleware))
        // Add request ID tracing middleware
        .layer(axum::middleware::from_fn(tracing_middleware))
        .with_state(app_state);

    Ok(app)
}

async fn tracing_middleware(
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    // Extract or generate request ID
    let request_id = request
        .headers()
        .get("X-Request-ID")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    // Store request ID in extensions
    request.extensions_mut().insert(request_id.clone());

    let span = tracing::span!(
        tracing::Level::INFO,
        "request",
        request_id = %request_id,
        method = %request.method(),
        uri = %request.uri()
    );
    let _guard = span.enter();

    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert("X-Request-ID", request_id.parse().unwrap());
    response
}
