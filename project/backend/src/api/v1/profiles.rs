use crate::{
    api::{
        dto::identity::{PublicDeckResponse, PublicProfileResponse},
        error::ApiError,
        extractors::CurrentUser,
        response::{ApiResponse, ApiResult},
    },
    services::profiles,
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
) -> ApiResult<Vec<profiles::ActivityDay>> {
    Ok(ApiResponse::ok(
        profiles::public_activity(&state, &username).await?,
    ))
}

async fn my_activity(
    State(state): State<AppState>,
    user: CurrentUser,
) -> ApiResult<MyActivityResponse> {
    let activity = profiles::my_activity(&state, user.id).await?;
    Ok(ApiResponse::ok(MyActivityResponse {
        days: activity.days,
        day_streak: activity.current,
        max_day_streak: activity.maximum,
        skips_left: activity.skips_left,
        monthly_skips: crate::utils::streaks::MONTHLY_SKIPS,
    }))
}

#[derive(serde::Serialize)]
pub struct MyActivityResponse {
    days: Vec<profiles::ActivityDay>,
    day_streak: u32,
    max_day_streak: u32,
    skips_left: u32,
    monthly_skips: u32,
}

async fn get_public_decks(
    State(state): State<AppState>,
    Path(username): Path<String>,
    page: crate::common::pagination::Pagination,
) -> crate::api::response::PaginatedResult<PublicDeckResponse> {
    Ok(profiles::public_decks(&state, &username, page)
        .await?
        .map(Into::into)
        .into())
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
    let (mime, bytes) = profiles::avatar(&state, asset).await?;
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
