use crate::api::response::{ApiResponse, ApiResult};
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use super::dto::*;
use crate::api::error::ApiError;
use crate::api::extractors::CurrentUser;
use crate::repositories::rbac_repo;
use crate::services::auth as auth_service;
use crate::services::rbac;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct VerifyEmailQuery {
    pub token: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(p): Json<RegisterPayload>,
) -> Result<(StatusCode, ApiResponse<MessageResponse>), ApiError> {
    auth_service::register(&state, &p.username, &p.email, &p.password, p.consent).await?;
    Ok((
        StatusCode::ACCEPTED,
        ApiResponse::ok(MessageResponse {
            message: "Регистрация инициирована. Проверьте почту.".into(),
        }),
    ))
}

pub async fn request_password_reset(
    State(state): State<AppState>,
    Json(payload): Json<PasswordResetRequestPayload>,
) -> ApiResult<MessageResponse> {
    auth_service::request_password_reset(&state, &payload.email).await?;
    Ok(ApiResponse::ok(MessageResponse {
        message:
            "Если аккаунт с таким email существует, на него отправлена ссылка для сброса пароля."
                .into(),
    }))
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(payload): Json<PasswordResetPayload>,
) -> ApiResult<MessageResponse> {
    auth_service::reset_password(&state, &payload.token, &payload.password).await?;
    Ok(ApiResponse::ok(MessageResponse {
        message: "Пароль успешно изменён. Войдите с новым паролем.".into(),
    }))
}

pub async fn verify_email(
    State(state): State<AppState>,
    Query(q): Query<VerifyEmailQuery>,
) -> ApiResult<MessageResponse> {
    auth_service::verify_email(&state, &q.token).await?;
    Ok(ApiResponse::ok(MessageResponse {
        message: "Email подтверждён".into(),
    }))
}

pub async fn resend_verification(
    State(state): State<AppState>,
    Json(p): Json<ResendPayload>,
) -> ApiResult<MessageResponse> {
    auth_service::resend_verification(&state, &p.email).await?;
    Ok(ApiResponse::ok(MessageResponse {
        message: "Письмо отправлено".into(),
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(p): Json<LoginPayload>,
) -> ApiResult<LoginResponse> {
    let challenge = auth_service::login(&state, &p.identifier, &p.password).await?;
    Ok(ApiResponse::ok(LoginResponse {
        challenge_token: challenge,
    }))
}

pub async fn verify_2fa(
    State(state): State<AppState>,
    Json(p): Json<Verify2faPayload>,
) -> ApiResult<TokenPairResponse> {
    let pair = auth_service::verify_2fa(&state, &p.challenge_token, &p.code).await?;
    Ok(ApiResponse::ok(TokenPairResponse {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        expires_in: pair.expires_in,
        token_type: "Bearer",
    }))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(p): Json<RefreshPayload>,
) -> ApiResult<TokenPairResponse> {
    let pair = auth_service::refresh(&state, &p.refresh_token).await?;
    Ok(ApiResponse::ok(TokenPairResponse {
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

pub async fn sessions(
    State(state): State<AppState>,
    user: CurrentUser,
) -> ApiResult<Vec<SessionResponse>> {
    let sessions = auth_service::sessions(&state, user.id).await?;
    Ok(ApiResponse::ok(
        sessions
            .into_iter()
            .map(|session| SessionResponse {
                current: user.session_id == Some(session.id),
                id: session.id,
                created_at: session.created_at,
                expires_at: session.expires_at,
            })
            .collect(),
    ))
}

pub async fn revoke_session(
    State(state): State<AppState>,
    user: CurrentUser,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> Result<StatusCode, ApiError> {
    auth_service::revoke_session(&state, user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn me(State(state): State<AppState>, user: CurrentUser) -> ApiResult<MeResponse> {
    let db_user = auth_service::me(&state, user.id).await?;
    let roles = rbac_repo::load_user_role_names(&state.db, user.id).await?;
    let permissions = rbac::load_permissions_cached(&state, user.id).await?;

    Ok(ApiResponse::ok(MeResponse {
        id: db_user.id,
        display_name: db_user.display_name,
        avatar_asset_id: db_user.avatar_asset_id,
        username: db_user.username,
        email: db_user.email,
        roles,
        permissions,
    }))
}
