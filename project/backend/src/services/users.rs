use crate::{
    common::pagination::{Page, Pagination},
    models::user::AdminUser,
    repositories::user_repo,
    services::{error::ServiceError, rbac},
    state::AppState,
};

pub async fn list(
    state: &AppState,
    pagination: Pagination,
    query: &str,
) -> Result<Page<AdminUser>, ServiceError> {
    let query = query.trim();
    if query.chars().count() > 255 {
        return Err(ServiceError::Validation(
            "Поисковый запрос слишком длинный".into(),
        ));
    }
    Ok(user_repo::list(&state.db, pagination, query).await?)
}

pub async fn get(state: &AppState, id: u32) -> Result<AdminUser, ServiceError> {
    user_repo::get_admin_user(&state.db, id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn update_email(
    state: &AppState,
    id: u32,
    email: &str,
) -> Result<AdminUser, ServiceError> {
    let email = email.trim();
    if email.len() > 255 || email.parse::<lettre::Address>().is_err() {
        return Err(ServiceError::Validation("Укажите корректный email".into()));
    }
    match user_repo::update_email(&state.db, id, email).await {
        Ok(user) => user.ok_or(ServiceError::NotFound),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            Err(ServiceError::Conflict("Этот email уже используется"))
        }
        Err(error) => Err(error.into()),
    }
}

pub async fn delete(state: &AppState, actor: u32, id: u32) -> Result<(), ServiceError> {
    if actor == id {
        return Err(ServiceError::Conflict(
            "Нельзя удалить собственную учётную запись",
        ));
    }
    if !user_repo::delete(&state.db, id).await? {
        return Err(ServiceError::NotFound);
    }
    rbac::invalidate_user_cache(state, id).await;
    Ok(())
}
