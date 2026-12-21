mod administration;
mod analytics;
mod build_info;
pub mod dto;
pub mod handlers;
mod test_user;
mod users;

use crate::state::AppState;
use axum::{
    Router,
    routing::{delete, get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(administration::routes())
        .route(
            "/build-info",
            get(build_info::get).post(build_info::trigger_update),
        )
        .route("/analytics/overview", get(analytics::overview))
        .route("/analytics/research", get(analytics::research))
        .route("/analytics/users", get(analytics::users))
        .route("/analytics/users/{id}", get(analytics::user))
        .route(
            "/test-user",
            get(test_user::status).delete(test_user::delete),
        )
        .route("/test-user/reset", post(test_user::reset))
        .route("/test-user/2fa-code", post(test_user::issue_code))
        .route("/users", get(users::list))
        .route(
            "/users/{id}",
            get(users::get)
                .patch(users::update_email)
                .delete(users::delete),
        )
        .route("/permissions", get(handlers::list_permissions))
        .route(
            "/roles",
            get(handlers::list_roles).post(handlers::create_role),
        )
        .route(
            "/roles/{id}",
            get(handlers::get_role)
                .put(handlers::rename_role)
                .delete(handlers::delete_role),
        )
        .route(
            "/roles/{id}/permissions",
            post(handlers::add_role_permissions),
        )
        .route(
            "/roles/{id}/permissions/{code}",
            delete(handlers::remove_role_permission),
        )
        .route(
            "/users/{id}/roles",
            get(handlers::list_user_roles).post(handlers::assign_user_role),
        )
        .route(
            "/users/{id}/roles/{role_id}",
            delete(handlers::unassign_user_role),
        )
}
