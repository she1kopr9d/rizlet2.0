use super::error::error_response;
use crate::common::pagination::Pagination;
use axum::{
    extract::{FromRequestParts, Query},
    http::{StatusCode, request::Parts},
    response::Response,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct PaginationParams {
    page: Option<String>,
    per_page: Option<String>,
}

fn invalid(field: &str, message: &str) -> Response {
    error_response(
        StatusCode::UNPROCESSABLE_ENTITY,
        "validation_error",
        "Ошибка валидации",
        json!({ (field): message }),
    )
}

impl<S: Send + Sync> FromRequestParts<S> for Pagination {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Response> {
        let Query(params) = Query::<PaginationParams>::from_request_parts(parts, state)
            .await
            .map_err(|_| invalid("query", "Проверьте параметры пагинации и уберите дубликаты"))?;
        let page = params
            .page
            .as_deref()
            .unwrap_or("1")
            .parse()
            .map_err(|_| invalid("page", "Ожидается целое положительное число"))?;
        let per_page = params
            .per_page
            .as_deref()
            .unwrap_or("20")
            .parse()
            .map_err(|_| invalid("per_page", "Ожидается целое число от 1 до 100"))?;
        Pagination::new(page, per_page).map_err(|(field, msg)| invalid(field, msg))
    }
}
