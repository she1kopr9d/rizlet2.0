use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::{
    api::{
        error::ApiError,
        extractors::Requires,
        response::{ApiResponse, ApiResult, PaginatedResult},
    },
    common::pagination::Pagination,
    models::user::AdminUser,
    rbac::permissions::{UsersRead, UsersWrite},
    services::users,
    state::AppState,
};

#[derive(Deserialize)]
pub struct UserSearch {
    q: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateEmail {
    email: String,
}

pub async fn list(
    State(state): State<AppState>,
    _: Requires<UsersRead>,
    pagination: Pagination,
    Query(search): Query<UserSearch>,
) -> PaginatedResult<AdminUser> {
    Ok(
        users::list(&state, pagination, search.q.as_deref().unwrap_or_default())
            .await?
            .into(),
    )
}

pub async fn get(
    State(state): State<AppState>,
    _: Requires<UsersRead>,
    Path(id): Path<u64>,
) -> ApiResult<AdminUser> {
    Ok(ApiResponse::ok(users::get(&state, id).await?))
}

pub async fn update_email(
    State(state): State<AppState>,
    _: Requires<UsersWrite>,
    Path(id): Path<u64>,
    Json(body): Json<UpdateEmail>,
) -> ApiResult<AdminUser> {
    Ok(ApiResponse::ok(
        users::update_email(&state, id, &body.email).await?,
    ))
}

pub async fn delete(
    State(state): State<AppState>,
    actor: Requires<UsersWrite>,
    Path(id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    users::delete(&state, actor.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
