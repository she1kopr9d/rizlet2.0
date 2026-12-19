use crate::services::error::ServiceError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub struct ApiError(pub ServiceError);

impl From<ServiceError> for ApiError {
    fn from(e: ServiceError) -> Self {
        ApiError(e)
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        ApiError(ServiceError::Internal(e.to_string()))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self.0 {
            ServiceError::Validation(m) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_error",
                m.clone(),
            ),
            ServiceError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Неверные данные".into(),
            ),
            ServiceError::Forbidden => {
                (StatusCode::FORBIDDEN, "forbidden", "Доступ запрещён".into())
            }
            ServiceError::NotFound => (StatusCode::NOT_FOUND, "not_found", "Не найдено".into()),
            ServiceError::Conflict(m) => (StatusCode::CONFLICT, "conflict", m.to_string()),
            ServiceError::TooManyRequests => (
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_requests",
                "Попробуйте позже".into(),
            ),
            ServiceError::Internal(m) => {
                tracing::error!(error = %m, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Внутренняя ошибка".into(),
                )
            }
        };
        error_response(status, code, &message, json!({}))
    }
}

pub fn error_response(
    status: StatusCode,
    code: &str,
    message: &str,
    details: serde_json::Value,
) -> Response {
    (
        status,
        Json(json!({"error":{"code":code,"message":message,"details":details}})),
    )
        .into_response()
}

// Axum returns plain text for extractor rejections and unmatched routes.
pub async fn normalize_rejection(response: Response) -> Response {
    use axum::http::header;
    let status = response.status();
    if !(status.is_client_error() || status.is_server_error())
        || response
            .headers()
            .get(header::CONTENT_TYPE)
            .is_some_and(|v| v == "application/json")
    {
        return response;
    }
    let (code, message) = match status {
        StatusCode::NOT_FOUND => ("not_found", "Не найдено"),
        StatusCode::METHOD_NOT_ALLOWED => ("method_not_allowed", "Метод не поддерживается"),
        StatusCode::UNPROCESSABLE_ENTITY => ("validation_error", "Проверьте поля запроса"),
        StatusCode::UNSUPPORTED_MEDIA_TYPE => {
            ("unsupported_media_type", "Ожидается application/json")
        }
        StatusCode::PAYLOAD_TOO_LARGE => ("payload_too_large", "Слишком большой запрос"),
        s if s.is_server_error() => ("internal_error", "Внутренняя ошибка"),
        _ => ("bad_request", "Некорректный запрос"),
    };
    let mut result = error_response(status, code, message, json!({}));
    if let Some(allow) = response.headers().get(header::ALLOW) {
        result.headers_mut().insert(header::ALLOW, allow.clone());
    }
    result
}
