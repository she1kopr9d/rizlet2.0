use crate::{
    api::{extractors::Requires, response::ApiResponse},
    rbac::permissions::AdminPanel,
    state::AppState,
};
use axum::{extract::State, http::header, response::IntoResponse};

pub async fn get(State(state): State<AppState>, _: Requires<AdminPanel>) -> impl IntoResponse {
    (
        [(header::CACHE_CONTROL, "no-store")],
        ApiResponse::ok(state.build_info),
    )
}
