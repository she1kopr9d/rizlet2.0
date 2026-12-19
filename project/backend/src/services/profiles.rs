use crate::{
    repositories::user_repo,
    services::error::ServiceError,
    state::AppState,
};

pub async fn get_public_username(state: &AppState, username: &str) -> Result<String, ServiceError> {
    user_repo::find_public_username(&state.db, username)
        .await?
        .ok_or(ServiceError::NotFound)
}
