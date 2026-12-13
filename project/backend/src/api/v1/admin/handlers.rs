use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::api::error::ApiError;
use crate::api::extractors::Requires;
use crate::rbac::permissions::{RolesManage, ALL};
use crate::repositories::rbac_repo;
use crate::services::{error::ServiceError, rbac};
use crate::state::AppState;
use super::dto::*;

pub async fn list_permissions(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
) -> Result<Json<Vec<PermissionResponse>>, ApiError> {
    let rows = rbac_repo::list_all_permissions(&state.db).await?;
    Ok(Json(rows.into_iter().map(|(id, code, v)| PermissionResponse {
        id, code, verbose_name: v,
    }).collect()))
}

pub async fn list_roles(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
) -> Result<Json<Vec<RoleResponse>>, ApiError> {
    let roles = rbac_repo::list_roles(&state.db).await?;
    let mut out = Vec::with_capacity(roles.len());
    for role in roles {
        let permissions = rbac_repo::load_role_permissions(&state.db, role.id).await?;
        out.push(RoleResponse {
            id: role.id,
            verbose_name: role.verbose_name,
            permissions,
        });
    }
    Ok(Json(out))
}

pub async fn create_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Json(p): Json<CreateRolePayload>,
) -> Result<(StatusCode, Json<RoleResponse>), ApiError> {
    let name = p.verbose_name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(ServiceError::Validation("verbose_name: 1-100 символов".into()).into());
    }
    if rbac_repo::find_role_by_name(&state.db, name).await?.is_some() {
        return Err(ServiceError::Conflict("роль с таким именем уже существует").into());
    }

    let id = rbac_repo::create_role(&state.db, name).await?;
    Ok((StatusCode::CREATED, Json(RoleResponse {
        id, verbose_name: name.to_string(), permissions: vec![],
    })))
}

pub async fn delete_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(role_id): Path<u32>,
) -> Result<StatusCode, ApiError> {
    rbac_repo::delete_role(&state.db, role_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_role_permissions(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(role_id): Path<u32>,
    Json(p): Json<SetRolePermissionsPayload>,
) -> Result<Json<RoleResponse>, ApiError> {
    let known: std::collections::HashSet<&'static str> = ALL.iter().map(|p| p.code).collect();
    for code in &p.codes {
        if !known.contains(code.as_str()) {
            return Err(ServiceError::Validation(
                format!("unknown permission code: {code}")
            ).into());
        }
    }

    let role = rbac_repo::list_roles(&state.db).await?
        .into_iter().find(|r| r.id == role_id)
        .ok_or(ServiceError::NotFound)?;

    rbac_repo::replace_role_permissions(&state.db, role_id, &p.codes).await?;

    for uid in rbac_repo::user_ids_with_role(&state.db, role_id).await? {
        rbac::invalidate_user_cache(&state, uid).await;
    }

    Ok(Json(RoleResponse {
        id: role_id,
        verbose_name: role.verbose_name,
        permissions: p.codes,
    }))
}

pub async fn assign_user_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(user_id): Path<u32>,
    Json(p): Json<AssignUserRolePayload>,
) -> Result<StatusCode, ApiError> {
    rbac_repo::assign_role(&state.db, user_id, p.role_id).await?;
    rbac::invalidate_user_cache(&state, user_id).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn unassign_user_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path((user_id, role_id)): Path<(u32, u32)>,
) -> Result<StatusCode, ApiError> {
    rbac_repo::unassign_role(&state.db, user_id, role_id).await?;
    rbac::invalidate_user_cache(&state, user_id).await;
    Ok(StatusCode::NO_CONTENT)
}