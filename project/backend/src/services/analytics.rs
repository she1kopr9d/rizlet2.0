pub use crate::models::analytics::{Overview, ResearchSummary, UserDetail, UserSummary};
use crate::{
    common::pagination::{Page, Pagination},
    repositories::analytics,
    services::error::ServiceError,
    state::AppState,
};
fn period_days(days: Option<u32>) -> Result<u32, ServiceError> {
    let days = days.unwrap_or(30);
    if matches!(days, 7 | 30 | 90) {
        Ok(days)
    } else {
        Err(ServiceError::Validation(
            "Период должен быть 7, 30 или 90 дней".into(),
        ))
    }
}

pub async fn overview(state: &AppState, days: Option<u32>) -> Result<Overview, ServiceError> {
    Ok(analytics::overview(&state.db, period_days(days)?).await?)
}

pub async fn users(
    state: &AppState,
    days: Option<u32>,
    page: Pagination,
) -> Result<Page<UserSummary>, ServiceError> {
    Ok(analytics::users(&state.db, period_days(days)?, page).await?)
}

pub async fn research(
    state: &AppState,
    days: Option<u32>,
) -> Result<ResearchSummary, ServiceError> {
    Ok(analytics::research(&state.db, period_days(days)?).await?)
}

pub async fn user(
    state: &AppState,
    id: u64,
    days: Option<u32>,
    page: crate::common::pagination::Pagination,
) -> Result<UserDetail, ServiceError> {
    analytics::user(&state.db, id, period_days(days)?, page)
        .await?
        .ok_or(ServiceError::NotFound)
}
