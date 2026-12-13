use std::time::Duration;
use crate::state::AppState;
use crate::repositories::rbac_repo;
use crate::services::error::ServiceError;

const PERM_CACHE_TTL: Duration = Duration::from_secs(300);

fn perms_key(user_id: u32) -> String {
    format!("perms:user:{user_id}")
}

pub async fn load_permissions_cached(
    state: &AppState,
    user_id: u32,
) -> Result<Vec<String>, ServiceError> {
    let key = perms_key(user_id);

    if let Some(json) = state.cache.get(&key).await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
    {
        if let Ok(perms) = serde_json::from_str::<Vec<String>>(&json) {
            return Ok(perms);
        }
    }

    let perms = rbac_repo::load_user_permission_codes(&state.db, user_id).await?;
    let json = serde_json::to_string(&perms)
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    state.cache.set(&key, &json, PERM_CACHE_TTL).await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    Ok(perms)
}

pub async fn invalidate_user_cache(state: &AppState, user_id: u32) {
    state.cache.delete(&perms_key(user_id)).await.ok();
}

pub async fn require_permission(
    state: &AppState,
    user_id: u32,
    code: &str,
) -> Result<(), ServiceError> {
    let perms = load_permissions_cached(state, user_id).await?;
    if perms.iter().any(|p| p == code) {
        Ok(())
    } else {
        Err(ServiceError::Forbidden)
    }
}