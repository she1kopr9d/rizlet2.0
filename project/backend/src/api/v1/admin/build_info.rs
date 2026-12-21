use crate::{
    api::{error::ApiError, extractors::Requires, response::ApiResponse},
    rbac::permissions::AdminPanel,
    services::error::ServiceError,
    state::AppState,
};
use axum::{
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
};
use tokio::{io::AsyncWriteExt, net::UnixStream};

pub async fn get(State(state): State<AppState>, _: Requires<AdminPanel>) -> impl IntoResponse {
    (
        [(header::CACHE_CONTROL, "no-store")],
        ApiResponse::ok(state.build_info),
    )
}

pub async fn trigger_update(_: Requires<AdminPanel>) -> Result<impl IntoResponse, ApiError> {
    let mut socket = UnixStream::connect("/run/rizlet-deploy-trigger.sock")
        .await
        .map_err(|_| {
            ApiError(ServiceError::Conflict(
                "Автоматическое обновление не настроено на сервере",
            ))
        })?;
    socket
        .write_all(b"DEPLOY\n")
        .await
        .map_err(|error| ApiError(ServiceError::Internal(error.to_string())))?;
    Ok((
        StatusCode::ACCEPTED,
        ApiResponse::ok("Проверка обновления запущена"),
    ))
}
