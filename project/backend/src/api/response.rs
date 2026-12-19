use super::error::ApiError;
use crate::common::pagination::{Page, PaginationMeta};
use axum::{
    Json,
    response::{IntoResponse, Response},
};
use serde::Serialize;

pub type ApiResult<T> = Result<ApiResponse<T>, ApiError>;
pub type PaginatedResult<T> = ApiResult<Vec<T>>;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    meta: Option<PaginationMeta>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self { data, meta: None }
    }
}

impl<T> From<Page<T>> for ApiResponse<Vec<T>> {
    fn from(page: Page<T>) -> Self {
        Self {
            data: page.items,
            meta: Some(page.meta),
        }
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}
