use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct TestUserStatus {
    pub active: bool,
    pub deck_count: usize,
    pub module_count: usize,
    pub due_review_count: usize,
}

#[derive(Serialize)]
pub struct TestUserCredentials {
    pub username: &'static str,
    pub email: &'static str,
    pub password: String,
    pub deck_titles: [&'static str; 4],
    pub cards_per_deck: usize,
}

#[derive(Serialize)]
pub struct TestUserCode {
    pub code: String,
}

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

#[derive(Deserialize)]
pub struct AssignmentQuery {
    pub role_id: Option<u64>,
    #[serde(default)]
    pub available: bool,
}

#[derive(Serialize)]
pub struct RoleBrief {
    pub id: u64,
    pub verbose_name: String,
}
