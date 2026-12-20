use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;

/// Read projection for `languages`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LanguageDto {
    pub code: String,
    pub name: String,
    pub native_name: String,
}

/// Read projection for `tags`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct TagDto {
    pub slug: String,
    pub name: String,
}

/// Read projection for `decks`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct DeckDto {
    pub deck_id: u64,
    pub creator_id: u64,
    pub owner_id: u64,
    pub source_code: String,
    pub target_code: String,
    pub parent_deck_id: Option<u64>,
    pub title: String,
    pub is_public: bool,
    pub created_at: DateTime<Utc>,
}

/// Read projection for `deck_tags`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct DeckTagDto {
    pub slug: String,
    pub deck_id: u64,
}

/// Read projection for `deck_subscriptions`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct DeckSubscriptionDto {
    pub user_id: u64,
    pub deck_id: u64,
    pub subscribed_at: DateTime<Utc>,
}

/// Read projection for `assets`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AssetDto {
    pub asset_id: u64,
    pub uploader_id: u64,
    pub kind: String,
    pub body: Option<String>,
    pub file_uri: Option<String>,
    pub mime_type: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Read projection for `cards`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CardDto {
    pub card_id: u64,
    pub deck_id: u64,
    pub position: u32,
}

/// Read projection for `blocks`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct BlockDto {
    pub block_id: u64,
    pub card_id: u64,
    pub asset_id: u64,
    pub position: u32,
    pub mode: String,
    pub base_weight: Decimal,
}
