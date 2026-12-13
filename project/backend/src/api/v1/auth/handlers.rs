use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    Json,
};
use serde::Deserialize;

use crate::api::error::ApiError;
use crate::services::{auth as auth_service, error::ServiceError, jwt};
use crate::state::AppState;
use super::dto::*;
use crate::api::extractors::CurrentUser;
use crate::repositories::rbac_repo;
use crate::services::rbac;

#[derive(Deserialize)]
pub struct VerifyEmailQuery {
    pub token: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(p): Json<RegisterPayload>,
) -> Result<(StatusCode, Json<MessageResponse>), ApiError> {
    auth_service::register(&state, &p.username, &p.email, &p.password).await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(MessageResponse {
            message: "Регистрация инициирована. Проверьте почту.".into(),
        }),
    ))
}

pub async fn verify_email(
    State(state): State<AppState>,
    Query(q): Query<VerifyEmailQuery>,
) -> Result<Json<MessageResponse>, ApiError> {
    auth_service::verify_email(&state, &q.token).await?;
    Ok(Json(MessageResponse { message: "Email подтверждён".into() }))
}

pub async fn resend_verification(
    State(state): State<AppState>,
    Json(p): Json<ResendPayload>,
) -> Result<Json<MessageResponse>, ApiError> {
    auth_service::resend_verification(&state, &p.email).await?;
    Ok(Json(MessageResponse { message: "Письмо отправлено".into() }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(p): Json<LoginPayload>,
) -> Result<Json<LoginResponse>, ApiError> {
    let challenge = auth_service::login(&state, &p.identifier, &p.password).await?;
    Ok(Json(LoginResponse { challenge_token: challenge }))
}

pub async fn verify_2fa(
    State(state): State<AppState>,
    Json(p): Json<Verify2faPayload>,
) -> Result<Json<TokenPairResponse>, ApiError> {
    let pair = auth_service::verify_2fa(&state, &p.challenge_token, &p.code).await?;
    Ok(Json(TokenPairResponse {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        expires_in: pair.expires_in,
        token_type: "Bearer",
    }))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(p): Json<RefreshPayload>,
) -> Result<Json<TokenPairResponse>, ApiError> {
    let pair = auth_service::refresh(&state, &p.refresh_token).await?;
    Ok(Json(TokenPairResponse {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        expires_in: pair.expires_in,
        token_type: "Bearer",
    }))
}

pub async fn logout(
    State(state): State<AppState>,
    Json(p): Json<LogoutPayload>,
) -> Result<StatusCode, ApiError> {
    auth_service::logout(&state, &p.refresh_token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn me(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<Json<MeResponse>, ApiError> {
    let db_user = auth_service::me(&state, user.id).await?;
    let roles = rbac_repo::load_user_role_names(&state.db, user.id).await?;
    let permissions = rbac::load_permissions_cached(&state, user.id).await?;

    Ok(Json(MeResponse {
        id: db_user.id,
        username: db_user.username,
        email: db_user.email,
        roles,
        permissions,
    }))
}
