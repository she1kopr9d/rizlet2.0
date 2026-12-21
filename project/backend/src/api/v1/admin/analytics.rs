use axum::extract::{Path, Query, State};
use serde::Deserialize;

use crate::{
    api::{
        error::ApiError,
        extractors::Requires,
        response::{ApiResponse, ApiResult, PaginatedResult},
    },
    common::pagination::Pagination,
    rbac::permissions::AnalyticsView,
    repositories::analytics as repository,
    services::error::ServiceError,
    state::AppState,
};

#[derive(Deserialize)]
pub struct PeriodQuery {
    days: Option<u32>,
}

fn period_days(query: &PeriodQuery) -> Result<u32, ApiError> {
    let days = query.days.unwrap_or(30);
    if matches!(days, 7 | 30 | 90) {
        Ok(days)
    } else {
        Err(ServiceError::Validation("Период должен быть 7, 30 или 90 дней".into()).into())
    }
}

pub async fn overview(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Query(query): Query<PeriodQuery>,
) -> ApiResult<repository::Overview> {
    Ok(ApiResponse::ok(
        repository::overview(&state.db, period_days(&query)?).await?,
    ))
}

pub async fn users(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Query(query): Query<PeriodQuery>,
    pagination: Pagination,
) -> PaginatedResult<repository::UserSummary> {
    Ok(
        repository::users(&state.db, period_days(&query)?, pagination)
            .await?
            .into(),
    )
}

pub async fn research(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Query(query): Query<PeriodQuery>,
) -> ApiResult<repository::ResearchSummary> {
    Ok(ApiResponse::ok(
        repository::research(&state.db, period_days(&query)?).await?,
    ))
}

pub async fn user(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Path(id): Path<u64>,
    Query(query): Query<PeriodQuery>,
) -> ApiResult<repository::UserDetail> {
    repository::user(&state.db, id, period_days(&query)?)
        .await?
        .map(ApiResponse::ok)
        .ok_or_else(|| ServiceError::NotFound.into())
}
