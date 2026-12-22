use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use std::marker::PhantomData;

use crate::api::error::ApiError;
use crate::rbac::permissions::Permission;

use crate::services::{auth, error::ServiceError, rbac};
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
        let (id, session_id) = auth::authenticate_session(state, token).await?;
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
