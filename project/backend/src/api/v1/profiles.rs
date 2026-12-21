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
        .route("/me/activity", get(my_activity))
        .route("/{username}/activity", get(public_activity))
        .route("/{username}", get(get_profile))
        .route("/{username}/decks", get(get_public_decks))
        .route("/avatars/{asset}", get(avatar))
}

async fn public_activity(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> ApiResult<Vec<user_repo::ActivityDay>> {
    Ok(ApiResponse::ok(
        user_repo::public_activity_days(&state.db, &username).await?,
    ))
}

async fn my_activity(
    State(state): State<AppState>,
    user: CurrentUser,
) -> ApiResult<MyActivityResponse> {
    Ok(ApiResponse::ok(MyActivityResponse {
        days: user_repo::activity_days(&state.db, user.id).await?,
        max_day_streak: user_repo::max_day_streak(&state.db, user.id).await?,
    }))
}

#[derive(serde::Serialize)]
pub struct MyActivityResponse {
    days: Vec<user_repo::ActivityDay>,
    max_day_streak: u32,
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
