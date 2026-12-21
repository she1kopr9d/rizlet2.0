pub mod admin;
pub mod auth;
pub mod decks;
pub mod learning;
pub mod profiles;

use crate::state::AppState;
use axum::Router;

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/auth", auth::routes())
        .nest("/admin", admin::routes())
        .nest("/profiles", profiles::routes())
        .nest("/decks", decks::routes())
        .nest("/learning", learning::routes())
}
