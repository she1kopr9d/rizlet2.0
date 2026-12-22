use super::dto::*;
use crate::{
    api::{
        dto::identity::{PermissionResponse, RoleResponse},
        error::ApiError,
        extractors::Requires,
        response::{ApiResponse, ApiResult, PaginatedResult},
    },
    common::pagination::Pagination,
    rbac::permissions::RolesManage,
    services::rbac,
    state::AppState,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

pub async fn list_permissions(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    pagination: Pagination,
    Query(filter): Query<AssignmentQuery>,
) -> PaginatedResult<PermissionResponse> {
    Ok(
        rbac::list_permissions(&state, pagination, filter.role_id, filter.available)
            .await?
            .map(Into::into)
            .into(),
    )
}

pub async fn list_roles(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    pagination: Pagination,
) -> PaginatedResult<RoleResponse> {
    Ok(rbac::list_roles(&state, pagination)
        .await?
        .map(Into::into)
        .into())
}

pub async fn get_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(id): Path<u64>,
) -> ApiResult<RoleResponse> {
    Ok(ApiResponse::ok(rbac::get_role(&state, id).await?.into()))
}

pub async fn create_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Json(p): Json<CreateRolePayload>,
) -> Result<(StatusCode, ApiResponse<RoleResponse>), ApiError> {
    Ok((
        StatusCode::CREATED,
        ApiResponse::ok(rbac::create_role(&state, &p.verbose_name).await?.into()),
    ))
}

pub async fn rename_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(role_id): Path<u64>,
    Json(p): Json<RenameRolePayload>,
) -> ApiResult<RoleResponse> {
    Ok(ApiResponse::ok(
        rbac::rename_role(&state, role_id, &p.verbose_name)
            .await?
            .into(),
    ))
}

pub async fn delete_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(role_id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    rbac::delete_role(&state, role_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_role_permissions(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(role_id): Path<u64>,
    Json(p): Json<AddRolePermissionsPayload>,
) -> ApiResult<RoleResponse> {
    Ok(ApiResponse::ok(
        rbac::add_role_permissions(&state, role_id, &p.codes)
            .await?
            .into(),
    ))
}

pub async fn remove_role_permission(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path((role_id, code)): Path<(u64, String)>,
) -> ApiResult<RoleResponse> {
    Ok(ApiResponse::ok(
        rbac::remove_role_permission(&state, role_id, &code)
            .await?
            .into(),
    ))
}

pub async fn list_user_roles(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(user_id): Path<u64>,
    page: Pagination,
    Query(filter): Query<AssignmentQuery>,
) -> PaginatedResult<RoleBrief> {
    Ok(
        rbac::list_user_roles(&state, user_id, page, filter.available)
            .await?
            .map(|(id, verbose_name)| RoleBrief { id, verbose_name })
            .into(),
    )
}

pub async fn assign_user_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path(user_id): Path<u64>,
    Json(p): Json<AssignUserRolePayload>,
) -> Result<StatusCode, ApiError> {
    rbac::assign_user_role(&state, user_id, p.role_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn unassign_user_role(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    Path((user_id, role_id)): Path<(u64, u64)>,
) -> Result<StatusCode, ApiError> {
    rbac::unassign_user_role(&state, user_id, role_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
