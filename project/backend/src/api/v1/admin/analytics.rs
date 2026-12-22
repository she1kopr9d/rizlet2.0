use axum::extract::{Path, Query, State};
use serde::Deserialize;

use crate::{
    api::{
        extractors::Requires,
        response::{ApiResponse, ApiResult, PaginatedResult},
    },
    common::pagination::Pagination,
    rbac::permissions::AnalyticsView,
    services::analytics,
    state::AppState,
};

#[derive(Deserialize)]
pub struct PeriodQuery {
    days: Option<u32>,
}

pub async fn overview(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Query(query): Query<PeriodQuery>,
) -> ApiResult<analytics::Overview> {
    Ok(ApiResponse::ok(
        analytics::overview(&state, query.days).await?,
    ))
}

pub async fn users(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Query(query): Query<PeriodQuery>,
    pagination: Pagination,
) -> PaginatedResult<analytics::UserSummary> {
    Ok(analytics::users(&state, query.days, pagination)
        .await?
        .into())
}

pub async fn research(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Query(query): Query<PeriodQuery>,
) -> ApiResult<analytics::ResearchSummary> {
    Ok(ApiResponse::ok(
        analytics::research(&state, query.days).await?,
    ))
}

pub async fn user(
    State(state): State<AppState>,
    _: Requires<AnalyticsView>,
    Path(id): Path<u64>,
    Query(query): Query<PeriodQuery>,
    page: crate::common::pagination::Pagination,
) -> ApiResult<analytics::UserDetail> {
    Ok(ApiResponse::ok(
        analytics::user(&state, id, query.days, page).await?,
    ))
}
