use axum::{extract::State, http::header, response::IntoResponse};

use crate::{
    api::{extractors::Requires, response::ApiResponse},
    rbac::permissions::AdminPanel,
    services::test_user,
    state::AppState,
};

use super::dto::{TestUserCode, TestUserCredentials, TestUserStatus};

pub async fn status(State(state): State<AppState>, _: Requires<AdminPanel>) -> impl IntoResponse {
    let response = match test_user::status(&state.db).await {
        Ok((active, deck_count, module_count, due_review_count)) => {
            Ok(ApiResponse::ok(TestUserStatus {
                active,
                deck_count,
                module_count,
                due_review_count,
            }))
        }
        Err(error) => Err(crate::api::error::ApiError::from(error)),
    };
    ([(header::CACHE_CONTROL, "no-store")], response)
}

pub async fn reset(
    State(state): State<AppState>,
    admin: Requires<AdminPanel>,
) -> impl IntoResponse {
    tracing::info!(admin_id = admin.user_id, "Administrator reset test user");
    let response = match test_user::reset(&state).await {
        Ok(credentials) => Ok(ApiResponse::ok(TestUserCredentials {
            username: credentials.username,
            email: credentials.email,
            password: credentials.password,
            deck_titles: credentials.deck_titles,
            cards_per_deck: credentials.cards_per_deck,
        })),
        Err(error) => Err(crate::api::error::ApiError::from(error)),
    };
    ([(header::CACHE_CONTROL, "no-store")], response)
}

pub async fn issue_code(
    State(state): State<AppState>,
    admin: Requires<AdminPanel>,
) -> impl IntoResponse {
    tracing::info!(
        admin_id = admin.user_id,
        "Administrator issued test-user sign-in code"
    );
    let response = match test_user::issue_code(&state).await {
        Ok(code) => Ok(ApiResponse::ok(TestUserCode { code })),
        Err(error) => Err(crate::api::error::ApiError::from(error)),
    };
    ([(header::CACHE_CONTROL, "no-store")], response)
}

pub async fn delete(
    State(state): State<AppState>,
    admin: Requires<AdminPanel>,
) -> impl IntoResponse {
    tracing::info!(
        admin_id = admin.user_id,
        "Administrator requested test-user deletion"
    );
    let response = match test_user::delete_test_user(&state).await {
        Ok(deleted) => Ok(ApiResponse::ok(deleted)),
        Err(error) => Err(crate::api::error::ApiError::from(error)),
    };
    ([(header::CACHE_CONTROL, "no-store")], response)
}
