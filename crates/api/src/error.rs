use axum::{extract::Request, http::StatusCode, middleware::Next, response::Response};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use trading_i18n::{ApiError, ErrorCode, I18n, Language};

/// Standard error response schema
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ErrorResponse {
    /// Stable machine-readable error code
    #[schema(example = "AUTH_INVALID_API_KEY")]
    pub code: String,

    /// Localized human-readable error message
    #[schema(example = "مفتاح API غير صالح")]
    pub message: String,

    /// Optional structured details for debugging (non-sensitive)
    #[schema(example = r#"{"fields": {"start_date": "validation.invalid_date"}}"#)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,

    /// Request ID for tracing
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub request_id: String,

    /// Server timestamp
    #[schema(example = "2024-01-11T12:00:00Z")]
    pub timestamp: String,
}

impl ErrorResponse {
    pub fn new(
        code: ErrorCode,
        lang: Language,
        i18n: &I18n,
        request_id: String,
        details: Option<serde_json::Value>,
    ) -> Self {
        let message = i18n.t(lang, code.i18n_key());

        Self {
            code: code.as_str().to_string(),
            message,
            details,
            request_id,
            timestamp: Utc::now().to_rfc3339(),
        }
    }
}

/// Convert ApiError to ErrorResponse with context
pub fn error_to_response(
    error: ApiError,
    lang: Language,
    i18n: &I18n,
    request_id: String,
) -> (StatusCode, axum::Json<ErrorResponse>) {
    let error_code = error.error_code();
    let details = match &error {
        ApiError::Validation { fields, .. } => fields.clone(),
        _ => None,
    };

    let error_response = ErrorResponse::new(error_code, lang, i18n, request_id, details);
    // Convert http::StatusCode to axum::http::StatusCode (they're compatible)
    let status = StatusCode::from_u16(error.http_status().as_u16())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    (status, axum::Json(error_response))
}

/// Language extraction middleware
pub async fn language_middleware(mut request: Request, next: Next) -> Response {
    // Extract language from various sources (priority order)
    let lang = extract_language(&request);

    // Store in request extensions for handlers to use
    request.extensions_mut().insert(lang);

    // Also store i18n instance
    request.extensions_mut().insert(Arc::new(I18n::new()));

    next.run(request).await
}

/// Extract language from request (priority: X-Lang header > Accept-Language > default Arabic)
fn extract_language(request: &Request) -> Language {
    // 1. Check X-Lang header
    if let Some(lang_header) = request.headers().get("X-Lang") {
        if let Ok(lang_str) = lang_header.to_str() {
            return Language::from_str(lang_str);
        }
    }

    // 2. Check Accept-Language header
    if let Some(accept_lang) = request.headers().get("Accept-Language") {
        if let Ok(accept_str) = accept_lang.to_str() {
            // Parse Accept-Language (e.g., "en-US,en;q=0.9,ar;q=0.8")
            for part in accept_str.split(',') {
                let lang_part = part.split(';').next().unwrap_or("").trim();
                if lang_part.starts_with("en") {
                    return Language::English;
                }
                if lang_part.starts_with("ar") {
                    return Language::Arabic;
                }
            }
        }
    }

    // 3. Check query parameter (for debugging)
    if let Some(query) = request.uri().query() {
        for param in query.split('&') {
            if let Some((key, value)) = param.split_once('=') {
                if key == "lang" {
                    return Language::from_str(value);
                }
            }
        }
    }

    // 4. Default to Arabic
    Language::Arabic
}

/// Helper to get language from request extensions
pub fn get_language(request: &Request) -> Language {
    request
        .extensions()
        .get::<Language>()
        .copied()
        .unwrap_or(Language::Arabic)
}

/// Helper to get i18n from request extensions
pub fn get_i18n(request: &Request) -> Arc<I18n> {
    request
        .extensions()
        .get::<Arc<I18n>>()
        .cloned()
        .unwrap_or_else(|| Arc::new(I18n::new()))
}

/// Helper to get request ID from request extensions
pub fn get_request_id(request: &Request) -> String {
    request
        .extensions()
        .get::<String>()
        .cloned()
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
}
