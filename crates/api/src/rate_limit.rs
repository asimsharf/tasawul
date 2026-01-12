use axum::{extract::Request, http::StatusCode, middleware::Next, response::Response};
use redis::AsyncCommands;
use std::sync::Arc;
use tracing::warn;

const RATE_LIMIT_PREFIX: &str = "rate_limit:";

pub struct RateLimiter {
    client: redis::Client,
    max_requests: u32,
    window_seconds: u64,
}

impl RateLimiter {
    pub async fn new(
        redis_url: &str,
        max_requests: u32,
        window_seconds: u64,
    ) -> anyhow::Result<Self> {
        let client = redis::Client::open(redis_url)?;
        Ok(Self {
            client,
            max_requests,
            window_seconds,
        })
    }

    pub async fn check_rate_limit(&self, api_key: &str) -> Result<bool, redis::RedisError> {
        let mut conn = self.client.get_async_connection().await?;
        let key = format!("{}{}", RATE_LIMIT_PREFIX, api_key);

        // Increment counter
        let count: u32 = conn.incr(&key, 1).await?;

        // Set expiration on first request
        if count == 1 {
            conn.expire::<_, ()>(&key, self.window_seconds as i64)
                .await?;
        }

        Ok(count <= self.max_requests)
    }
}

pub async fn rate_limit_middleware(
    axum::extract::State(limiter): axum::extract::State<Arc<RateLimiter>>,
    headers: axum::http::HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let api_key = headers
        .get("X-API-Key")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    match limiter.check_rate_limit(api_key).await {
        Ok(true) => Ok(next.run(request).await),
        Ok(false) => {
            warn!("Rate limit exceeded for API key");
            Err(StatusCode::TOO_MANY_REQUESTS)
        }
        Err(e) => {
            warn!("Redis error during rate limiting: {}", e);
            // Allow request if Redis is down (fail open)
            Ok(next.run(request).await)
        }
    }
}
