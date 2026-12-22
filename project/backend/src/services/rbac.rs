use crate::repositories::rbac_repo;
use crate::services::error::ServiceError;
use crate::state::AppState;
use crate::{
    common::pagination::{Page, Pagination},
    models::{permission::Permission, role::RoleWithPermissions},
    rbac::permissions::ALL,
    repositories::user_repo,
};
use std::time::Duration;

const PERM_CACHE_TTL: Duration = Duration::from_secs(300);

fn perms_key(user_id: u64) -> String {
    format!("perms:user:{user_id}")
}

pub async fn load_permissions_cached(
    state: &AppState,
    user_id: u64,
) -> Result<Vec<String>, ServiceError> {
    let key = perms_key(user_id);

    if let Some(json) = state
        .cache
        .get(&key)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
        && let Ok(perms) = serde_json::from_str::<Vec<String>>(&json)
    {
        return Ok(perms);
    }

    let perms = rbac_repo::load_user_permission_codes(&state.db, user_id).await?;
    let json = serde_json::to_string(&perms).map_err(|e| ServiceError::Internal(e.to_string()))?;
    state
        .cache
        .set(&key, &json, PERM_CACHE_TTL)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    Ok(perms)
}

pub async fn invalidate_user_cache(state: &AppState, user_id: u64) {
    state.cache.delete(&perms_key(user_id)).await.ok();
}

pub async fn require_permission(
    state: &AppState,
    user_id: u64,
    code: &str,
) -> Result<(), ServiceError> {
    let perms = rbac_repo::load_user_permission_codes(&state.db, user_id).await?;
    if perms.iter().any(|p| p == code) {
        Ok(())
    } else {
        Err(ServiceError::Forbidden)
    }
}

pub async fn list_roles(
    state: &AppState,
    pagination: Pagination,
) -> Result<Page<RoleWithPermissions>, ServiceError> {
    Ok(rbac_repo::list_roles(&state.db, pagination).await?)
}

pub async fn list_permissions(
    state: &AppState,
    pagination: Pagination,
    role_id: Option<u64>,
    available: bool,
) -> Result<Page<Permission>, ServiceError> {
    Ok(rbac_repo::list_permissions(&state.db, pagination, role_id, available).await?)
}

pub async fn get_role(state: &AppState, id: u64) -> Result<RoleWithPermissions, ServiceError> {
    let role = rbac_repo::find_role_by_id(&state.db, id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let permissions = rbac_repo::load_role_permissions(&state.db, id).await?;
    Ok(RoleWithPermissions {
        id,
        verbose_name: role.verbose_name,
        permissions,
    })
}

async fn invalidate_role(state: &AppState, role_id: u64) -> Result<(), ServiceError> {
    for uid in rbac_repo::user_ids_with_role(&state.db, role_id).await? {
        invalidate_user_cache(state, uid).await;
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<&str, ServiceError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(ServiceError::Validation(
            "verbose_name: 1-80 символов".into(),
        ));
    }
    Ok(name)
}

pub async fn create_role(
    state: &AppState,
    name: &str,
) -> Result<RoleWithPermissions, ServiceError> {
    let name = validate_name(name)?;
    if rbac_repo::find_role_by_name(&state.db, name)
        .await?
        .is_some()
    {
        return Err(ServiceError::Conflict("роль с таким именем уже существует"));
    }

    let id = rbac_repo::create_role(&state.db, name).await?;
    Ok(RoleWithPermissions {
        id,
        verbose_name: name.to_string(),
        permissions: vec![],
    })
}

pub async fn rename_role(
    state: &AppState,
    role_id: u64,
    name: &str,
) -> Result<RoleWithPermissions, ServiceError> {
    let name = validate_name(name)?;

    let role = rbac_repo::find_role_by_id(&state.db, role_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    if name != role.verbose_name
        && rbac_repo::find_role_by_name(&state.db, name)
            .await?
            .is_some()
    {
        return Err(ServiceError::Conflict("роль с таким именем уже существует"));
    }

    rbac_repo::rename_role(&state.db, role_id, name).await?;
    invalidate_role(state, role_id).await?;
    let permissions = rbac_repo::load_role_permissions(&state.db, role_id).await?;

    Ok(RoleWithPermissions {
        id: role_id,
        verbose_name: name.to_string(),
        permissions,
    })
}

pub async fn delete_role(state: &AppState, role_id: u64) -> Result<(), ServiceError> {
    rbac_repo::find_role_by_id(&state.db, role_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    let affected = rbac_repo::user_ids_with_role(&state.db, role_id).await?;
    rbac_repo::delete_role(&state.db, role_id).await?;

    for uid in affected {
        invalidate_user_cache(state, uid).await;
    }

    Ok(())
}

pub async fn add_role_permissions(
    state: &AppState,
    role_id: u64,
    codes: &[String],
) -> Result<RoleWithPermissions, ServiceError> {
    let known: std::collections::HashSet<&'static str> = ALL.iter().map(|p| p.code).collect();
    for code in codes {
        if !known.contains(code.as_str()) {
            return Err(ServiceError::Validation(format!(
                "unknown permission code: {code}"
            )));
        }
    }

    let role = rbac_repo::find_role_by_id(&state.db, role_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    rbac_repo::add_role_permissions(&state.db, role_id, codes).await?;

    invalidate_role(state, role_id).await?;
    let permissions = rbac_repo::load_role_permissions(&state.db, role_id).await?;

    Ok(RoleWithPermissions {
        id: role_id,
        verbose_name: role.verbose_name,
        permissions,
    })
}

pub async fn remove_role_permission(
    state: &AppState,
    role_id: u64,
    code: &str,
) -> Result<RoleWithPermissions, ServiceError> {
    let role = rbac_repo::find_role_by_id(&state.db, role_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    rbac_repo::remove_role_permission(&state.db, role_id, code).await?;

    invalidate_role(state, role_id).await?;
    let permissions = rbac_repo::load_role_permissions(&state.db, role_id).await?;

    Ok(RoleWithPermissions {
        id: role_id,
        verbose_name: role.verbose_name,
        permissions,
    })
}

pub async fn list_user_roles(
    state: &AppState,
    user_id: u64,
    page: Pagination,
    available: bool,
) -> Result<Page<(u64, String)>, ServiceError> {
    user_repo::find_by_id(&state.db, user_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    let roles = rbac_repo::load_user_roles_brief(&state.db, user_id, page, available).await?;

    Ok(roles)
}

pub async fn assign_user_role(
    state: &AppState,
    user_id: u64,
    role_id: u64,
) -> Result<(), ServiceError> {
    user_repo::find_by_id(&state.db, user_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    rbac_repo::find_role_by_id(&state.db, role_id)
        .await?
        .ok_or_else(|| ServiceError::Validation("role_id не существует".into()))?;

    rbac_repo::assign_role(&state.db, user_id, role_id).await?;
    invalidate_user_cache(state, user_id).await;
    Ok(())
}

pub async fn unassign_user_role(
    state: &AppState,
    user_id: u64,
    role_id: u64,
) -> Result<(), ServiceError> {
    rbac_repo::unassign_role(&state.db, user_id, role_id).await?;
    invalidate_user_cache(state, user_id).await;
    Ok(())
}

pub async fn role_names(state: &AppState, id: u64) -> Result<Vec<String>, ServiceError> {
    Ok(rbac_repo::load_user_role_names(&state.db, id).await?)
}
