use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;
use crate::services::error::ServiceError;

pub struct ApiError(pub ServiceError);

impl From<ServiceError> for ApiError {
    fn from(e: ServiceError) -> Self { ApiError(e) }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        ApiError(ServiceError::Internal(e.to_string()))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self.0 {
            ServiceError::Validation(m) => (StatusCode::UNPROCESSABLE_ENTITY, "validation_error", m.clone()),
            ServiceError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized", "Неверные данные".into()),
            ServiceError::Forbidden => (StatusCode::FORBIDDEN, "forbidden", "Доступ запрещён".into()),
            ServiceError::NotFound => (StatusCode::NOT_FOUND, "not_found", "Не найдено".into()),
            ServiceError::Conflict(m) => (StatusCode::CONFLICT, "conflict", m.to_string()),
            ServiceError::TooManyRequests => (StatusCode::TOO_MANY_REQUESTS, "too_many_requests", "Попробуйте позже".into()),
            ServiceError::Internal(m) => {
                tracing::error!(error = %m, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error", "Внутренняя ошибка".into())
            }
        };
        (status, Json(json!({ "error": code, "message": message }))).into_response()
    }
}