pub mod dto;
pub mod handlers;

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/permissions", get(handlers::list_permissions))
        .route("/roles", get(handlers::list_roles).post(handlers::create_role))
        .route("/roles/{id}", put(handlers::rename_role).delete(handlers::delete_role))
        .route("/roles/{id}/permissions", post(handlers::add_role_permissions))
        .route("/roles/{id}/permissions/{code}", delete(handlers::remove_role_permission))
        .route("/users/{id}/roles", get(handlers::list_user_roles).post(handlers::assign_user_role))
        .route("/users/{id}/roles/{role_id}", delete(handlers::unassign_user_role))
}