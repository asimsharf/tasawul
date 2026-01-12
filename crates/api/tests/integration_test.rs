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

    // Use stub provider to generate test data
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
async fn test_backtest_flow() {
    // Setup: Get test database and Redis
    let database_url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let redis_url = std::env::var("TEST_REDIS_URL").expect("TEST_REDIS_URL must be set");
    let pool = PgPool::connect(&database_url).await.unwrap();

    // Clean up any existing test data
    sqlx::query("DELETE FROM equity_curve WHERE run_id IN (SELECT id FROM backtest_runs WHERE market = 'US')")
        .execute(&pool)
        .await
        .ok();
    sqlx::query(
        "DELETE FROM trades WHERE run_id IN (SELECT id FROM backtest_runs WHERE market = 'US')",
    )
    .execute(&pool)
    .await
    .ok();
    sqlx::query("DELETE FROM orders WHERE symbol = 'AAPL'")
        .execute(&pool)
        .await
        .ok();
    sqlx::query("DELETE FROM backtest_runs WHERE market = 'US'")
        .execute(&pool)
        .await
        .ok();
    sqlx::query("DELETE FROM candles WHERE symbol = 'AAPL' AND market = 'US'")
        .execute(&pool)
        .await
        .ok();

    // Insert test candles
    insert_test_candles(&pool, Market::US, "AAPL").await;

    // Create API key for auth
    use trading_shared::BacktestRepository;
    let repo = BacktestRepository::new(pool.clone());
    let api_key = create_test_api_key(&pool).await;

    // Create test app
    let app = create_test_app().await.unwrap();

    // 1. POST /backtests - Enqueue backtest job
    let request_body = serde_json::json!({
        "market": "US",
        "symbols": ["AAPL"],
        "start_date": "2023-01-01",
        "end_date": "2023-01-10",
        "strategy": "trend_v1",
        "initial_capital": 100000.0
    });

    let request = Request::builder()
        .method("POST")
        .uri("/backtests")
        .header("content-type", "application/json")
        .header("X-API-Key", &api_key)
        .body(Body::from(serde_json::to_string(&request_body).unwrap()))
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::ACCEPTED); // 202 Accepted

    // Read response body
    let body = response.into_body();
    let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    let backtest_response: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

    let run_id = backtest_response["id"].as_str().unwrap();
    let run_id_uuid = uuid::Uuid::parse_str(run_id).unwrap();
    assert_eq!(backtest_response["status"], "queued");

    // 2. Process job via worker (poll queue and process)
    use trading_shared::JobQueue;

    let queue = JobQueue::new(&redis_url).await.unwrap();

    // Poll for job and process it (simulate worker behavior)
    let mut job_processed = false;
    for _ in 0..10 {
        if let Ok(Some(mut job)) = queue.dequeue(Duration::from_secs(1)).await {
            // Update status to running
            repo.update_backtest_status(job.run_id, "running")
                .await
                .unwrap();
            repo.increment_attempts(job.run_id).await.unwrap();

            // Execute backtest (simplified - just run the backtest logic)
            use trading_backtest::{BacktestConfig, BacktestEngine, BacktestMetrics};
            use trading_core::{MarketConfig, RiskRules, Timeframe};
            use trading_data::{Calendar, DatabaseProvider};
            use trading_execution::{ExecutionConfig, FillModel, PaperBroker};
            use trading_strategies::TrendFollowingStrategy;

            let market = trading_core::Market::US;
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
            let symbols = vec![Symbol::new(market, "AAPL")];
            let initial_capital = rust_decimal::Decimal::from(100000);

            let market_config = MarketConfig::us();
            let calendar = trading_data::Calendar::new(market_config.clone());
            let strategy: Box<dyn trading_strategies::Strategy> =
                Box::new(TrendFollowingStrategy::default());
            let risk_rules = RiskRules::default();
            let exec_config = ExecutionConfig::us();
            let broker = Box::new(PaperBroker::new(
                Some(pool.clone()),
                exec_config,
                market_config,
            ));
            let fill_model = FillModel::default();

            let config = BacktestConfig {
                market,
                symbols: symbols.clone(),
                start_date: start,
                end_date: end,
                timeframe: Timeframe::Day1,
                initial_capital,
                risk_rules,
                fill_model,
            };

            let mut engine = BacktestEngine::new(config, calendar, broker, strategy);
            let provider = DatabaseProvider::new(pool.clone(), market);

            match engine.run(&provider).await {
                Ok(backtest_result) => {
                    let metrics = BacktestMetrics::calculate(
                        &backtest_result.equity_curve,
                        &backtest_result.trades,
                        backtest_result.initial_capital,
                        start,
                        end,
                    );

                    // Store trades and equity curve
                    repo.store_trades(job.run_id, &backtest_result.trades)
                        .await
                        .unwrap();
                    repo.store_equity_curve(job.run_id, &backtest_result.equity_curve)
                        .await
                        .unwrap();

                    // Update status to completed
                    repo.complete_backtest_run(job.run_id, backtest_result.final_equity, &metrics)
                        .await
                        .unwrap();
                    job_processed = true;
                    break;
                }
                Err(e) => {
                    repo.fail_backtest_run(job.run_id, &format!("{}", e), 1)
                        .await
                        .unwrap();
                    panic!("Backtest failed: {}", e);
                }
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    assert!(job_processed, "Job should have been processed");

    // 3. GET /backtests/:id - Get backtest status (with auth)
    let request = Request::builder()
        .method("GET")
        .uri(&format!("/backtests/{}", run_id))
        .header("X-API-Key", &api_key)
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let status_response: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

    assert_eq!(status_response["id"], run_id);
    assert_eq!(status_response["status"], "completed");
    assert!(status_response["metrics"].is_object());
    assert!(status_response["request_payload"].is_object());
    assert_eq!(status_response["attempts"], 1);

    // 4. GET /reports/:id - Get HTML report (with auth)
    let request = Request::builder()
        .method("GET")
        .uri(&format!("/reports/{}", run_id))
        .header("X-API-Key", &api_key)
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(html.contains("Backtest Report"));
    assert!(html.contains("Initial Capital"));

    // 5. Verify database persistence
    let run = repo.get_backtest_run(run_id_uuid).await.unwrap().unwrap();

    assert_eq!(run.status, "completed");
    assert!(run.metrics.is_some());
    assert!(run.final_equity.is_some());
    assert_eq!(run.attempts, 1);

    // Verify trades were stored with run_id
    let trade_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM trades WHERE run_id = $1")
        .bind(run_id_uuid)
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    assert!(trade_count > 0, "Trades should be stored with run_id");

    // Verify equity curve was stored
    let equity_curve = repo.get_equity_curve(run_id_uuid).await.unwrap();
    assert!(!equity_curve.is_empty(), "Equity curve should have entries");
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

#[tokio::test]
#[ignore]
async fn test_list_symbols() {
    let database_url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await.unwrap();

    // Insert test candles
    insert_test_candles(&pool, Market::US, "AAPL").await;
    insert_test_candles(&pool, Market::US, "MSFT").await;

    let app = create_test_app().await.unwrap();

    // GET /symbols?market=US
    let request = Request::builder()
        .method("GET")
        .uri("/symbols?market=US")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let symbols: Vec<serde_json::Value> = serde_json::from_slice(&bytes).unwrap();

    assert!(symbols.len() >= 2);
    let symbol_names: Vec<&str> = symbols
        .iter()
        .map(|s| s["symbol"].as_str().unwrap())
        .collect();
    assert!(symbol_names.contains(&"AAPL"));
    assert!(symbol_names.contains(&"MSFT"));
}
