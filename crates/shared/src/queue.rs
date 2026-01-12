use anyhow::Result;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

const BACKTEST_QUEUE: &str = "backtest:queue";
const BACKTEST_DLQ: &str = "backtest:dlq";
const BACKTEST_PROCESSING: &str = "backtest:processing";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestJob {
    pub run_id: Uuid,
    pub market: String,
    pub strategy: String,
    pub symbols: Vec<String>,
    pub start_date: String,
    pub end_date: String,
    pub initial_capital: String,
    pub retry_count: u32,
}

impl BacktestJob {
    pub fn new(
        run_id: Uuid,
        market: String,
        strategy: String,
        symbols: Vec<String>,
        start_date: String,
        end_date: String,
        initial_capital: String,
    ) -> Self {
        Self {
            run_id,
            market,
            strategy,
            symbols,
            start_date,
            end_date,
            initial_capital,
            retry_count: 0,
        }
    }

    pub fn with_retry(mut self) -> Self {
        self.retry_count += 1;
        self
    }
}

pub struct JobQueue {
    client: redis::Client,
}

impl JobQueue {
    pub async fn new(redis_url: &str) -> Result<Self> {
        let client = redis::Client::open(redis_url)?;
        Ok(Self { client })
    }

    pub async fn enqueue(&self, job: BacktestJob) -> Result<()> {
        let mut conn = self.client.get_async_connection().await?;
        let payload = serde_json::to_string(&job)?;
        conn.lpush::<_, _, ()>(BACKTEST_QUEUE, payload).await?;
        Ok(())
    }

    pub async fn dequeue(&self, timeout: Duration) -> Result<Option<BacktestJob>> {
        let mut conn = self.client.get_async_connection().await?;

        // Use BRPOP for blocking pop
        // Redis expects timeout in seconds as f64
        let result: Option<(String, String)> = conn
            .brpop::<_, _>(BACKTEST_QUEUE, timeout.as_secs_f64())
            .await?;

        if let Some((_queue, payload)) = result {
            // Store in processing set with run_id as key
            let job: BacktestJob = serde_json::from_str(&payload)?;
            let processing_key = format!("{}:{}", BACKTEST_PROCESSING, job.run_id);
            conn.set::<_, _, ()>(processing_key, &payload).await?;
            Ok(Some(job))
        } else {
            Ok(None)
        }
    }

    pub async fn acknowledge(&self, job: &BacktestJob) -> Result<()> {
        let mut conn = self.client.get_async_connection().await?;
        let key = format!("{}:{}", BACKTEST_PROCESSING, job.run_id);
        conn.del::<_, ()>(key).await?;
        Ok(())
    }

    pub async fn move_to_dlq(&self, job: BacktestJob) -> Result<()> {
        let mut conn = self.client.get_async_connection().await?;

        // Remove from processing
        let processing_key = format!("{}:{}", BACKTEST_PROCESSING, job.run_id);
        conn.del::<_, ()>(processing_key).await?;

        // Add to dead-letter queue
        let payload = serde_json::to_string(&job)?;
        conn.lpush::<_, _, ()>(BACKTEST_DLQ, payload).await?;
        Ok(())
    }

    pub async fn retry(&self, job: BacktestJob) -> Result<()> {
        let mut conn = self.client.get_async_connection().await?;

        // Remove from processing
        let processing_key = format!("{}:{}", BACKTEST_PROCESSING, job.run_id);
        conn.del::<_, ()>(processing_key).await?;

        // Re-enqueue with incremented retry count
        let retry_job = job.with_retry();
        let payload = serde_json::to_string(&retry_job)?;
        conn.lpush::<_, _, ()>(BACKTEST_QUEUE, payload).await?;
        Ok(())
    }
}
