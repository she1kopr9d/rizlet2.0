use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateRolePayload {
    pub verbose_name: String,
}

#[derive(Deserialize)]
pub struct RenameRolePayload {
    pub verbose_name: String,
}

#[derive(Deserialize)]
pub struct AddRolePermissionsPayload {
    pub codes: Vec<String>,
}

#[derive(Deserialize)]
pub struct AssignUserRolePayload {
    pub role_id: u64,
}

#[derive(Serialize)]
pub struct UserRolesResponse {
    pub user_id: u64,
    pub roles: Vec<RoleBrief>,
}

#[derive(Serialize)]
pub struct RoleBrief {
    pub id: u64,
    pub verbose_name: String,
}
