use crate::models::content;
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize)]
pub struct LanguageDto {
    pub code: String,
    pub name: String,
    pub native_name: String,
}

#[derive(Serialize)]
pub struct TagDto {
    pub slug: String,
    pub name: String,
}

#[derive(Serialize)]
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

impl From<content::Language> for LanguageDto {
    fn from(model: content::Language) -> Self {
        Self {
            code: model.code,
            name: model.name,
            native_name: model.native_name,
        }
    }
}

impl From<content::Tag> for TagDto {
    fn from(model: content::Tag) -> Self {
        Self {
            slug: model.slug,
            name: model.name,
        }
    }
}

impl From<content::Deck> for DeckDto {
    fn from(model: content::Deck) -> Self {
        Self {
            deck_id: model.deck_id,
            creator_id: model.creator_id,
            owner_id: model.owner_id,
            source_code: model.source_code,
            target_code: model.target_code,
            parent_deck_id: model.parent_deck_id,
            title: model.title,
            is_public: model.is_public,
            created_at: model.created_at,
        }
    }
}
