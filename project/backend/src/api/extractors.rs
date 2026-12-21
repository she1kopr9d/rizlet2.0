use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use std::marker::PhantomData;

use crate::api::error::ApiError;
use crate::rbac::permissions::Permission;
use crate::repositories::refresh_token_repo;
use crate::services::{error::ServiceError, jwt, rbac};
use crate::state::AppState;

pub struct CurrentUser {
    pub id: u64,
    pub session_id: Option<u64>,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(ServiceError::Unauthorized)?;
        let token = auth
            .strip_prefix("Bearer ")
            .ok_or(ServiceError::Unauthorized)?;
        let claims = jwt::decode_access(token, &state.config.jwt.secret)?;
        let id: u64 = claims.sub.parse().map_err(|_| ServiceError::Unauthorized)?;
        let session_id = claims.sid.ok_or(ServiceError::Unauthorized)?;
        if !refresh_token_repo::is_active(&state.db, id, session_id).await? {
            return Err(ServiceError::Unauthorized.into());
        }
        Ok(CurrentUser {
            id,
            session_id: Some(session_id),
        })
    }
}

pub struct Requires<P: Permission> {
    pub user_id: u64,
    _marker: PhantomData<P>,
}

impl<P: Permission> FromRequestParts<AppState> for Requires<P> {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = CurrentUser::from_request_parts(parts, state).await?;
        rbac::require_permission(state, user.id, P::CODE).await?;
        Ok(Requires {
            user_id: user.id,
            _marker: PhantomData,
        })
    }
}
