use sqlx::PgPool;
use std::sync::Arc;
use tracing::info;
use trading_api::create_app;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Connect to database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5433/trading".to_string());
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6380/".to_string());

    let pool = PgPool::connect(&database_url).await?;
    let pool = Arc::new(pool);

    let app = create_app(pool, &redis_url).await?;

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await?;
    info!("API server listening on http://0.0.0.0:3001");
    axum::serve(listener, app).await?;
    Ok(())
}
