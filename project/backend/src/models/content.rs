use chrono::{DateTime, Utc};
use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct Language {
    pub code: String,
    pub name: String,
    pub native_name: String,
}

#[derive(Debug, FromRow)]
pub struct Tag {
    pub slug: String,
    pub name: String,
}

#[derive(Debug, FromRow)]
pub struct Deck {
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

#[derive(Debug, FromRow)]
pub struct CardPreview {
    pub card_id: u64,
    pub position: u32,
    pub term: Option<String>,
    pub translation: Option<String>,
}

#[derive(Debug)]
pub struct Catalog {
    pub languages: Vec<Language>,
    pub tags: Vec<Tag>,
}

#[derive(Debug)]
pub struct DeckDetails {
    pub deck: Deck,
    pub cards: Vec<CardPreview>,
    pub cards_meta: crate::common::pagination::PaginationMeta,
    pub tags: Vec<Tag>,
    pub subscriber_count: i64,
}

#[derive(Debug, FromRow)]
pub struct UserDeckSummary {
    pub deck_id: u64,
    pub title: String,
    pub creator_id: u64,
    pub owner_id: u64,
    pub parent_deck_id: Option<u64>,
    pub source_code: String,
    pub target_code: String,
    pub is_public: bool,
    pub card_count: i64,
    pub subscribed: bool,
    pub used_in_learning: bool,
    pub creator_name: String,
    pub tags: String,
}

#[derive(Debug)]
pub struct UserDeckDetails {
    pub undo: Option<DeckUndo>,
    pub deck: UserDeckSummary,
    pub cards: Vec<CardPreview>,
    pub cards_meta: crate::common::pagination::PaginationMeta,
    pub editable: bool,
}

#[derive(FromRow)]
pub struct DeckBlockCopy {
    pub card_position: u32,
    pub block_position: u32,
    pub kind: String,
    pub body: Option<String>,
    pub file_uri: Option<String>,
    pub mime_type: Option<String>,
    pub file_data: Option<Vec<u8>>,
    pub mode: String,
    pub base_weight: rust_decimal::Decimal,
}

#[derive(FromRow)]
pub struct WordRow {
    pub card_id: u64,
    pub position: u32,
    pub term: Option<String>,
    pub translation: Option<String>,
    pub deck_id: u64,
    pub title: String,
    pub source_code: String,
    pub target_code: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckCommandKind {
    Create,
    Update,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DeckUndo {
    pub id: String,
    pub kind: DeckCommandKind,
}
