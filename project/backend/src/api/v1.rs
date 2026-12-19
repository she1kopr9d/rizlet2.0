pub mod auth;
pub mod admin;
pub mod profiles;

use axum::Router;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/auth", auth::routes())
        .nest("/admin", admin::routes())
        .nest("/profiles", profiles::routes())
}