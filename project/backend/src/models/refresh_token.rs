use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ActiveRefreshSession {
    pub id: u64,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}
