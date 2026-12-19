use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use serde::Serialize;

use crate::{
    api::{error::ApiError, response::ApiResponse},
    services::profiles,
    state::AppState,
};

#[derive(Serialize)]
pub struct PublicProfileResponse {
    pub username: String,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/{username}", get(get_profile))
}

async fn get_profile(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> Result<Json<ApiResponse<PublicProfileResponse>>, ApiError> {
    let username = profiles::get_public_username(&state, &username).await?;
    Ok(Json(ApiResponse::ok(PublicProfileResponse { username })))
}
