pub mod dto;
pub mod handlers;

use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(handlers::register))
        .route(
            "/password-reset/request",
            post(handlers::request_password_reset),
        )
        .route("/password-reset/confirm", post(handlers::reset_password))
        .route("/verify-email", get(handlers::verify_email))
        .route("/resend-verification", post(handlers::resend_verification))
        .route("/login", post(handlers::login))
        .route("/verify-2fa", post(handlers::verify_2fa))
        .route("/refresh", post(handlers::refresh))
        .route("/logout", post(handlers::logout))
        .route("/me", get(handlers::me))
        .route(
            "/me/avatar",
            axum::routing::put(super::profiles::upload)
                .delete(super::profiles::remove)
                .layer(axum::extract::DefaultBodyLimit::max(2 * 1024 * 1024)),
        )
        .route("/sessions", get(handlers::sessions))
        .route(
            "/sessions/{id}",
            axum::routing::delete(handlers::revoke_session),
        )
}
