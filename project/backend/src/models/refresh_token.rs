use chrono::{DateTime, Utc};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct ActiveRefreshSession {
    pub id: u64,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}
