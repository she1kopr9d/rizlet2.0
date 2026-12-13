use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct PermissionResponse {
    pub id: u32,
    pub code: String,
    pub verbose_name: String,
}

#[derive(Serialize)]
pub struct RoleResponse {
    pub id: u32,
    pub verbose_name: String,
    pub permissions: Vec<String>,
}

#[derive(Deserialize)]
pub struct CreateRolePayload {
    pub verbose_name: String,
}

#[derive(Deserialize)]
pub struct SetRolePermissionsPayload {
    pub codes: Vec<String>,
}

#[derive(Deserialize)]
pub struct AssignUserRolePayload {
    pub role_id: u32,
}