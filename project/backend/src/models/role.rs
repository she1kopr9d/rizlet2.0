use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Role {
    pub id: u64,
    pub verbose_name: String,
}
#[derive(Debug, Serialize)]
pub struct RoleWithPermissions {
    pub id: u64,
    pub verbose_name: String,
    pub permissions: Vec<String>,
}
