pub mod auth;
pub mod admin;
pub mod profiles;
pub mod decks;
pub mod learning;

use axum::Router;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/auth", auth::routes())
        .nest("/admin", admin::routes())
        .nest("/profiles", profiles::routes())
        .nest("/decks", decks::routes())
        .nest("/learning", learning::routes())
}
