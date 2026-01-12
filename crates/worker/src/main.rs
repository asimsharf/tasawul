use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use std::str::FromStr;
use std::time::Duration;
use tracing::{error, info, warn};
use trading_backtest::{BacktestConfig, BacktestEngine, BacktestMetrics};
use trading_core::{Market, MarketConfig, RiskRules, Symbol, Timeframe};
use trading_data::{Calendar, DatabaseProvider};
use trading_execution::{ExecutionConfig, FillModel, PaperBroker};
use trading_shared::{BacktestJob, BacktestRepository, JobQueue};
use trading_strategies::TrendFollowingStrategy;

const MAX_RETRIES: u32 = 3;
const POLL_TIMEOUT: Duration = Duration::from_secs(5);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5433/trading".to_string());
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6380/".to_string());

    let pool = PgPool::connect(&database_url).await?;
    let queue = JobQueue::new(&redis_url).await?;
    let repo = BacktestRepository::new(pool.clone());

    info!("Worker started. Polling for backtest jobs...");

    loop {
        match queue.dequeue(POLL_TIMEOUT).await {
            Ok(Some(job)) => {
                info!("Processing backtest job: {}", job.run_id);

                // Update status to running with started_at timestamp
                if let Err(e) = repo
                    .update_backtest_status_with_timestamps(
                        job.run_id,
                        "running",
                        Some(Utc::now()),
                        None,
                    )
                    .await
                {
                    error!("Failed to update status to running: {}", e);
                    continue;
                }

                // Increment attempts count
                if let Err(e) = repo.increment_attempts(job.run_id).await {
                    warn!("Failed to increment attempts: {}", e);
                }

                // Execute backtest
                let result = execute_backtest(pool.clone(), &job, &repo).await;

                match result {
                    Ok((backtest_result, metrics)) => {
                        // Store trades and equity curve (with run_id links)
                        if let Err(e) = repo.store_trades(job.run_id, &backtest_result.trades).await
                        {
                            error!("Failed to store trades: {}", e);
                        }
                        if let Err(e) = repo
                            .store_equity_curve(job.run_id, &backtest_result.equity_curve)
                            .await
                        {
                            error!("Failed to store equity curve: {}", e);
                        }

                        // Update status to completed with metrics and completed_at timestamp
                        if let Err(e) = repo
                            .complete_backtest_run(
                                job.run_id,
                                backtest_result.final_equity,
                                &metrics,
                            )
                            .await
                        {
                            error!("Failed to complete backtest run: {}", e);
                        } else {
                            // Ensure completed_at is set
                            let _ = repo
                                .update_backtest_status_with_timestamps(
                                    job.run_id,
                                    "completed",
                                    None,
                                    Some(Utc::now()),
                                )
                                .await;
                            info!("Backtest {} completed successfully", job.run_id);
                        }

                        // Acknowledge job
                        if let Err(e) = queue.acknowledge(&job).await {
                            error!("Failed to acknowledge job: {}", e);
                        }
                    }
                    Err(e) => {
                        error!("Backtest execution failed: {}", e);

                        // Check retry count
                        if job.retry_count < MAX_RETRIES {
                            warn!(
                                "Retrying job {} (attempt {})",
                                job.run_id,
                                job.retry_count + 1
                            );
                            if let Err(e) = queue.retry(job).await {
                                error!("Failed to retry job: {}", e);
                            }
                        } else {
                            // Move to dead-letter queue
                            error!("Max retries reached for job {}. Moving to DLQ", job.run_id);
                            let attempts = job.retry_count + 1;
                            if let Err(e) = repo
                                .fail_backtest_run(
                                    job.run_id,
                                    &format!(
                                        "Execution failed after {} retries: {}",
                                        MAX_RETRIES, e
                                    ),
                                    attempts,
                                )
                                .await
                            {
                                error!("Failed to update status to failed: {}", e);
                            }
                            if let Err(e) = queue.move_to_dlq(job).await {
                                error!("Failed to move job to DLQ: {}", e);
                            }
                        }
                    }
                }
            }
            Ok(None) => {
                // Timeout - continue polling
                continue;
            }
            Err(e) => {
                error!("Error dequeuing job: {}", e);
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

async fn execute_backtest(
    pool: PgPool,
    job: &BacktestJob,
    _repo: &BacktestRepository,
) -> Result<(trading_backtest::BacktestResult, BacktestMetrics)> {
    let market = Market::from_str(&job.market)
        .ok_or_else(|| anyhow::anyhow!("Invalid market: {}", job.market))?;

    let start = DateTime::parse_from_rfc3339(&job.start_date)
        .map_err(|e| anyhow::anyhow!("Invalid start_date: {}", e))?
        .with_timezone(&Utc);
    let end = DateTime::parse_from_rfc3339(&job.end_date)
        .map_err(|e| anyhow::anyhow!("Invalid end_date: {}", e))?
        .with_timezone(&Utc);

    let symbols: Vec<Symbol> = job
        .symbols
        .iter()
        .map(|s| Symbol::new(market, s.trim()))
        .collect();

    let initial_capital = rust_decimal::Decimal::from_str(&job.initial_capital)
        .map_err(|e| anyhow::anyhow!("Invalid initial_capital: {}", e))?;

    let market_config = match market {
        Market::US => MarketConfig::us(),
        Market::TADAWUL => MarketConfig::tadawul(),
    };
    let calendar = Calendar::new(market_config.clone());

    let strategy: Box<dyn trading_strategies::Strategy> = match job.strategy.as_str() {
        "trend_v1" => Box::new(TrendFollowingStrategy::default()),
        _ => return Err(anyhow::anyhow!("Unknown strategy: {}", job.strategy)),
    };

    let risk_rules = RiskRules::default();
    let exec_config = match market {
        Market::US => ExecutionConfig::us(),
        Market::TADAWUL => ExecutionConfig::tadawul(),
    };

    let broker = Box::new(PaperBroker::new(
        Some(pool.clone()),
        exec_config,
        market_config.clone(),
    ));

    let fill_model = FillModel::default();

    let config = BacktestConfig {
        market,
        symbols: symbols.clone(),
        start_date: start,
        end_date: end,
        timeframe: Timeframe::Day1,
        initial_capital,
        risk_rules: risk_rules.clone(),
        fill_model,
    };

    let mut engine = BacktestEngine::new(config, calendar, broker, strategy);
    let provider = DatabaseProvider::new(pool, market);

    info!(
        "Running backtest for {} symbols from {} to {}",
        symbols.len(),
        start,
        end
    );
    let result = engine.run(&provider).await?;

    let metrics = BacktestMetrics::calculate(
        &result.equity_curve,
        &result.trades,
        result.initial_capital,
        start,
        end,
    );

    Ok((result, metrics))
}
