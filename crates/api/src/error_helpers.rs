use crate::error::{error_to_response, get_i18n, get_language, get_request_id};
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use trading_i18n::ApiError;

/// Helper to convert ApiError to Response with proper context
pub fn api_error_to_response(request: &Request, error: ApiError) -> Response {
    let lang = get_language(request);
    let i18n = get_i18n(request);
    let request_id = get_request_id(request);

    let (status, json) = error_to_response(error, lang, &i18n, request_id);
    (status, json).into_response()
}

/// Result type alias for handlers
pub type ApiResult<T> = Result<T, ApiError>;
