use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: u64,
    pub display_name: String,
    pub avatar_asset_id: Option<u64>,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct AdminUser {
    pub id: u64,
    pub display_name: String,
    pub avatar_asset_id: Option<u64>,
    pub username: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct PublicProfile {
    pub username: String,
    pub display_name: String,
    pub avatar_asset_id: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub public_deck_count: i64,
    pub public_card_count: i64,
    pub day_streak: i64,
}

#[derive(Debug, FromRow)]
pub struct PublicDeck {
    pub deck_id: u64,
    pub title: String,
    pub source_code: String,
    pub target_code: String,
    pub card_count: i64,
    pub tags: String,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize)]
pub struct ActivityDay {
    pub date: chrono::NaiveDate,
    pub sessions: i64,
    pub passed_exams: i64,
}
