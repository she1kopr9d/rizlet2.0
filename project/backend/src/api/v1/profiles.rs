use crate::{
    api::{
        dto::identity::{PublicDeckResponse, PublicProfileResponse},
        error::ApiError,
        extractors::CurrentUser,
        response::{ApiResponse, ApiResult},
    },
    repositories::user_repo,
    services::{error::ServiceError, profiles},
    state::AppState,
};
use axum::{
    Router,
    body::Bytes,
    extract::{Path, State},
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/{username}", get(get_profile))
        .route("/{username}/decks", get(get_public_decks))
        .route("/avatars/{asset}", get(avatar))
}

async fn get_public_decks(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> ApiResult<Vec<PublicDeckResponse>> {
    Ok(ApiResponse::ok(
        profiles::public_decks(&state, &username)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}

async fn get_profile(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> ApiResult<PublicProfileResponse> {
    Ok(ApiResponse::ok(
        profiles::public_profile(&state, &username).await?.into(),
    ))
}

async fn avatar(
    State(state): State<AppState>,
    Path(asset): Path<u64>,
) -> Result<impl IntoResponse, ApiError> {
    let (mime, bytes) = user_repo::avatar(&state.db, asset)
        .await?
        .ok_or(ServiceError::NotFound)?;
    Ok((
        [
            (header::CONTENT_TYPE, mime.as_str()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        bytes,
    )
        .into_response())
}

#[derive(serde::Serialize)]
pub struct AvatarResponse {
    avatar_asset_id: Option<u64>,
}

pub async fn upload(
    State(state): State<AppState>,
    user: CurrentUser,
    body: Bytes,
) -> ApiResult<AvatarResponse> {
    Ok(ApiResponse::ok(AvatarResponse {
        avatar_asset_id: profiles::set_avatar(&state, user.id, Some(body)).await?,
    }))
}

pub async fn remove(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<StatusCode, ApiError> {
    profiles::set_avatar(&state, user.id, None).await?;
    Ok(StatusCode::NO_CONTENT)
}
