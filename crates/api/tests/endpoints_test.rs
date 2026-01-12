use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use tower::ServiceExt;
use trading_core::{Market, Symbol};
use trading_data::IngestionPipeline;
use trading_shared::BacktestRepository;
use uuid::Uuid;

// Helper to create test app
async fn create_test_app() -> anyhow::Result<axum::Router> {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5433/trading".to_string());
    let redis_url =
        std::env::var("TEST_REDIS_URL").unwrap_or_else(|_| "redis://localhost:6380/".to_string());
    let pool = sqlx::PgPool::connect(&database_url).await?;
    let pool = std::sync::Arc::new(pool);

    trading_api::create_app(pool, &redis_url).await
}

// Helper to create a test API key
async fn create_test_api_key(pool: &PgPool) -> String {
    use rand::distributions::Alphanumeric;
    use rand::{thread_rng, Rng};
    use sha2::{Digest, Sha256};

    let api_key: String = thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect();

    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let key_hash = format!("{:x}", hasher.finalize());

    sqlx::query!(
        r#"
        INSERT INTO api_keys (key_hash, user_label, is_active)
        VALUES ($1, $2, TRUE)
        ON CONFLICT (key_hash) DO NOTHING
        "#,
        key_hash,
        "test_key"
    )
    .execute(pool)
    .await
    .unwrap();

    api_key
}

// Helper to insert test candles
async fn insert_test_candles(pool: &PgPool, market: Market, symbol: &str) {
    let symbol_obj = Symbol::new(market, symbol);
    let start = DateTime::from_naive_utc_and_offset(
        chrono::NaiveDate::from_ymd_opt(2023, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
        Utc,
    );
    let end = DateTime::from_naive_utc_and_offset(
        chrono::NaiveDate::from_ymd_opt(2023, 1, 10)
            .unwrap()
            .and_hms_opt(23, 59, 59)
            .unwrap(),
        Utc,
    );

    let provider: Box<dyn trading_data::DataProvider> = match market {
        Market::US => Box::new(trading_data::USProvider::new()),
        Market::TADAWUL => Box::new(trading_data::TadawulProvider::new()),
    };

    let pipeline = IngestionPipeline::new(pool.clone());
    pipeline
        .ingest(
            &*provider,
            &symbol_obj,
            start,
            end,
            trading_core::Timeframe::Day1,
        )
        .await
        .unwrap();
}

#[tokio::test]
#[ignore] // Skip unless TEST_DATABASE_URL and TEST_REDIS_URL are set
async fn test_symbols_listing() {
    let database_url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await.unwrap();

    // Clean up
    sqlx::query("DELETE FROM candles WHERE market = 'US' AND symbol IN ('AAPL', 'MSFT')")
        .execute(&pool)
        .await
        .ok();

    // Insert test candles
    insert_test_candles(&pool, Market::US, "AAPL").await;
    insert_test_candles(&pool, Market::US, "MSFT").await;

    let api_key = create_test_api_key(&pool).await;
    let app = create_test_app().await.unwrap();

    // Test GET /symbols
    let request = Request::builder()
        .method("GET")
        .uri("/symbols?market=US&limit=50")
        .header("X-API-Key", &api_key)
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let result: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

    assert_eq!(result["market"], "US");
    let items = result["items"].as_array().unwrap();
    let symbols: Vec<&str> = items
        .iter()
        .map(|item| item["symbol"].as_str().unwrap())
        .collect();

    assert!(symbols.contains(&"AAPL"));
    assert!(symbols.contains(&"MSFT"));
}

#[tokio::test]
#[ignore]
async fn test_backtest_retrieval() {
    let database_url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await.unwrap();

    let api_key = create_test_api_key(&pool).await;
    let app = create_test_app().await.unwrap();

    // Create a test backtest run
    let run_id = Uuid::new_v4();
    let metrics_json = serde_json::json!({
        "total_return_pct": 0.05,
        "cagr": 0.05,
        "sharpe_ratio": 1.2,
        "max_drawdown_pct": 0.08,
        "win_rate": 0.55,
        "total_trades": 42
    });

    sqlx::query!(
        r#"
        INSERT INTO backtest_runs (
            id, market, strategy, symbols, start_date, end_date,
            initial_capital, status, metrics, created_at
        )
        VALUES ($1, 'US', 'trend_v1', ARRAY['AAPL'], NOW() - INTERVAL '1 day', NOW(), 100000, 'completed', $2, NOW())
        "#,
        run_id,
        metrics_json
    )
    .execute(&pool)
    .await
    .unwrap();

    // Test GET /backtests/:id
    let request = Request::builder()
        .method("GET")
        .uri(&format!("/backtests/{}", run_id))
        .header("X-API-Key", &api_key)
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let result: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

    assert_eq!(result["id"], run_id.to_string());
    assert_eq!(result["status"], "completed");
    assert!(result["metrics"].is_object());
}

#[tokio::test]
#[ignore]
async fn test_trades_equity_retrieval() {
    let database_url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await.unwrap();

    let api_key = create_test_api_key(&pool).await;
    let app = create_test_app().await.unwrap();

    // Create a test backtest run
    let run_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO backtest_runs (
            id, market, strategy, symbols, start_date, end_date,
            initial_capital, status, created_at
        )
        VALUES ($1, 'US', 'trend_v1', ARRAY['AAPL'], NOW() - INTERVAL '1 day', NOW(), 100000, 'completed', NOW())
        "#,
        run_id
    )
    .execute(&pool)
    .await
    .unwrap();

    // Insert test trades
    let trade_id = Uuid::new_v4();
    let order_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO orders (id, symbol, market, side, order_type, quantity, status, created_at)
        VALUES ($1, 'AAPL', 'US', 'Buy', 'Market', 100, 'filled', NOW())
        "#,
        order_id
    )
    .execute(&pool)
    .await
    .ok();

    sqlx::query!(
        r#"
        INSERT INTO trades (id, order_id, run_id, symbol, market, side, quantity, price, commission, timestamp)
        VALUES ($1, $2, $3, 'AAPL', 'US', 'Buy', 100, 150.0, 1.0, NOW())
        "#,
        trade_id,
        order_id,
        run_id
    )
    .execute(&pool)
    .await
    .unwrap();

    // Insert test equity curve
    sqlx::query!(
        r#"
        INSERT INTO equity_curve (run_id, timestamp, equity, cash)
        VALUES ($1, NOW(), 100000, 85000)
        "#,
        run_id
    )
    .execute(&pool)
    .await
    .unwrap();

    // Test GET /backtests/:id/trades
    let request = Request::builder()
        .method("GET")
        .uri(&format!("/backtests/{}/trades", run_id))
        .header("X-API-Key", &api_key)
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let trades: Vec<serde_json::Value> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(trades.len(), 1);
    assert_eq!(trades[0]["symbol"], "AAPL");

    // Test GET /backtests/:id/equity
    let request = Request::builder()
        .method("GET")
        .uri(&format!("/backtests/{}/equity", run_id))
        .header("X-API-Key", &api_key)
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let equity: Vec<serde_json::Value> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(equity.len(), 1);
    assert_eq!(equity[0]["equity"], 100000);
}

#[tokio::test]
#[ignore]
async fn test_auth_middleware() {
    let app = create_test_app().await.unwrap();

    // Test /health is public
    let request = Request::builder()
        .method("GET")
        .uri("/health")
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // Test /metrics is public
    let request = Request::builder()
        .method("GET")
        .uri("/metrics")
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // Test /backtests requires auth
    let request = Request::builder()
        .method("GET")
        .uri("/backtests")
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // Test /symbols requires auth
    let request = Request::builder()
        .method("GET")
        .uri("/symbols?market=US")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
