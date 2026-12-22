use crate::{
    api::{error::ApiError, extractors::Requires, response::ApiResponse},
    rbac::permissions::AdminPanel,
    services::deployment,
    state::AppState,
};
use axum::{
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
};

pub async fn get(State(state): State<AppState>, _: Requires<AdminPanel>) -> impl IntoResponse {
    (
        [(header::CACHE_CONTROL, "no-store")],
        ApiResponse::ok(state.build_info),
    )
}

pub async fn trigger_update(_: Requires<AdminPanel>) -> Result<impl IntoResponse, ApiError> {
    deployment::trigger_update().await?;
    Ok((
        StatusCode::ACCEPTED,
        ApiResponse::ok("Проверка обновления запущена"),
    ))
}
