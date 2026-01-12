use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use sqlx::PgPool;
use tower::ServiceExt;
use trading_data::IngestionPipeline;
use trading_shared::{BacktestJob, BacktestRepository, JobQueue};

async fn create_test_app() -> axum::Router {
    let database_url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let redis_url =
        std::env::var("TEST_REDIS_URL").unwrap_or_else(|_| "redis://localhost:6380/".to_string());

    let pool = sqlx::PgPool::connect(&database_url).await.unwrap();
    let pool = std::sync::Arc::new(pool);

    trading_api::create_app(pool, &redis_url).await.unwrap()
}

async fn insert_test_candles(pool: &PgPool, market: trading_core::Market, symbol: &str) {
    let symbol_obj = trading_core::Symbol::new(market, symbol);
    let start = chrono::DateTime::from_naive_utc_and_offset(
        chrono::NaiveDate::from_ymd_opt(2023, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
        chrono::Utc,
    );
    let end = chrono::DateTime::from_naive_utc_and_offset(
        chrono::NaiveDate::from_ymd_opt(2023, 1, 10)
            .unwrap()
            .and_hms_opt(23, 59, 59)
            .unwrap(),
        chrono::Utc,
    );

    let provider: Box<dyn trading_data::DataProvider> = match market {
        trading_core::Market::US => Box::new(trading_data::USProvider::new()),
        trading_core::Market::TADAWUL => Box::new(trading_data::TadawulProvider::new()),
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

async fn create_test_api_key(pool: &PgPool) -> String {
    use sha2::{Digest, Sha256};
    use uuid::Uuid;

    let api_key = Uuid::new_v4().to_string();
    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let key_hash = format!("{:x}", hasher.finalize());

    sqlx::query!(
        r#"
        INSERT INTO api_keys (key_hash, user_label, is_active)
        VALUES ($1, 'test', true)
        "#,
        key_hash
    )
    .execute(pool)
    .await
    .unwrap();

    api_key
}

#[tokio::test]
#[ignore] // Skip unless TEST_DATABASE_URL and TEST_REDIS_URL are set
async fn test_job_queue_flow() {
    let database_url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let redis_url =
        std::env::var("TEST_REDIS_URL").unwrap_or_else(|_| "redis://localhost:6380/".to_string());
    let pool = PgPool::connect(&database_url).await.unwrap();

    // Clean up
    sqlx::query("DELETE FROM backtest_runs WHERE market = 'US'")
        .execute(&pool)
        .await
        .ok();
    sqlx::query("DELETE FROM candles WHERE symbol = 'AAPL' AND market = 'US'")
        .execute(&pool)
        .await
        .ok();

    // Insert test data
    insert_test_candles(&pool, trading_core::Market::US, "AAPL").await;
    let api_key = create_test_api_key(&pool).await;

    // Create app
    let app = create_test_app().await;

    // 1. POST /backtests - Enqueue job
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
    assert_eq!(response.status(), StatusCode::ACCEPTED);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let backtest_response: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    let run_id = backtest_response["id"].as_str().unwrap();
    assert_eq!(backtest_response["status"], "queued");

    // 2. Verify job is in Redis queue
    let queue = JobQueue::new(&redis_url).await.unwrap();
    let job = queue
        .dequeue(std::time::Duration::from_secs(1))
        .await
        .unwrap();
    assert!(job.is_some());
    let job = job.unwrap();
    assert_eq!(job.run_id.to_string(), run_id);

    // 3. Verify status in database
    let repo = BacktestRepository::new(pool.clone());
    let run = repo
        .get_backtest_run(uuid::Uuid::parse_str(run_id).unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, "queued");

    // Cleanup
    sqlx::query!("DELETE FROM api_keys WHERE user_label = 'test'")
        .execute(&pool)
        .await
        .ok();
}
