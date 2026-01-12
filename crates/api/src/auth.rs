use axum::{
    extract::Request,
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use sqlx::{PgPool, Row};
use std::sync::Arc;
use tracing::{error, warn};

const API_KEY_HEADER: &str = "X-API-Key";

pub struct ApiKeyAuth {
    pool: Arc<PgPool>,
}

impl ApiKeyAuth {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    pub async fn verify_api_key(&self, api_key: &str) -> Result<bool, sqlx::Error> {
        use sha2::{Digest, Sha256};

        // Hash the provided API key
        let mut hasher = Sha256::new();
        hasher.update(api_key.as_bytes());
        let key_hash = format!("{:x}", hasher.finalize());

        // Check if key exists and is active
        let row = sqlx::query(
            r#"
            SELECT is_active, last_used_at
            FROM api_keys
            WHERE key_hash = $1
            "#,
        )
        .bind(&key_hash)
        .fetch_optional(&*self.pool)
        .await?;

        if let Some(row) = row {
            let is_active: bool = row.get("is_active");
            if is_active {
                // Update last_used_at
                sqlx::query(
                    r#"
                    UPDATE api_keys
                    SET last_used_at = NOW()
                    WHERE key_hash = $1
                    "#,
                )
                .bind(&key_hash)
                .execute(&*self.pool)
                .await?;

                return Ok(true);
            }
        }

        Ok(false)
    }
}

pub async fn auth_middleware(
    axum::extract::State(auth): axum::extract::State<Arc<ApiKeyAuth>>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let api_key = headers
        .get(API_KEY_HEADER)
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            warn!("Missing X-API-Key header");
            StatusCode::UNAUTHORIZED
        })?;

    match auth.verify_api_key(api_key).await {
        Ok(true) => Ok(next.run(request).await),
        Ok(false) => {
            warn!("Invalid API key");
            Err(StatusCode::UNAUTHORIZED)
        }
        Err(e) => {
            error!("Database error during auth: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    #[tokio::test]
    #[ignore] // Skip unless TEST_DATABASE_URL is set
    async fn test_verify_api_key() {
        let database_url =
            std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
        let pool = PgPool::connect(&database_url).await.unwrap();
        let auth = ApiKeyAuth::new(Arc::new(pool.clone()));

        // Create a test API key
        use sha2::{Digest, Sha256};
        use uuid::Uuid;

        let api_key = Uuid::new_v4().to_string();
        let mut hasher = Sha256::new();
        hasher.update(api_key.as_bytes());
        let key_hash = format!("{:x}", hasher.finalize());

        // Insert test key
        sqlx::query(
            r#"
            INSERT INTO api_keys (key_hash, user_label, is_active)
            VALUES ($1, 'test-key', true)
            "#,
        )
        .bind(&key_hash)
        .execute(&pool)
        .await
        .unwrap();

        // Test valid key
        assert!(auth.verify_api_key(&api_key).await.unwrap());

        // Test invalid key
        assert!(!auth.verify_api_key("invalid-key").await.unwrap());

        // Cleanup
        sqlx::query("DELETE FROM api_keys WHERE key_hash = $1")
            .bind(&key_hash)
            .execute(&pool)
            .await
            .ok();
    }
}
