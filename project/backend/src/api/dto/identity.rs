use chrono::{DateTime, Utc};
use serde::Serialize;

/// Read projection for `users`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct UserDto {
    pub user_id: u64,
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub avatar_asset_id: Option<u64>,
    pub created_at: DateTime<Utc>,
}

/// Read projection for `roles`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct RoleDto {
    pub role_id: u64,
    pub name: String,
}

/// Read projection for `permissions`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PermissionDto {
    pub permission_id: u64,
    pub code: String,
    pub name: String,
}

/// Read projection for `user_roles`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct UserRoleDto {
    pub role_id: u64,
    pub user_id: u64,
    pub assigned_at: DateTime<Utc>,
}

/// Read projection for `role_permissions`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct RolePermissionDto {
    pub permission_id: u64,
    pub role_id: u64,
}

/// Read projection for `refresh_tokens`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct RefreshTokenDto {
    pub token_id: u64,
    pub user_id: u64,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}
