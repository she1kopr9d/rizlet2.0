use super::{
    content::{DeckDto, LanguageDto, TagDto},
    learning::{
        BlockProgressDto, ExamDto, LearningSettingsDto, LessonDto, LessonTaskDto, ModuleDeckDto,
        ModuleDto, StudySessionDto, UserStatsDto,
    },
};
pub use crate::models::inputs::{
    CardInput, CatalogFilter, DeckInput, SettingsInput, StatsInput, TagInput, UserCardInput,
    UserCardsInput, UserDeckInput, UserDeckUpdate, UserTagInput,
};
use crate::models::{content, learning};
use serde::Serialize;

#[derive(Serialize)]
pub struct Catalog {
    pub languages: Vec<LanguageDto>,
    pub tags: Vec<TagDto>,
}

#[derive(Serialize)]
pub struct CardPreview {
    pub card_id: u64,
    pub position: u32,
    pub term: Option<String>,
    pub translation: Option<String>,
}

#[derive(Serialize)]
pub struct DeckDetails {
    pub deck: DeckDto,
    pub cards: Vec<CardPreview>,
    pub cards_meta: crate::common::pagination::PaginationMeta,
    pub tags: Vec<TagDto>,
    pub subscriber_count: i64,
}

#[derive(Serialize)]
pub struct LearnerDetails {
    pub modules_meta: crate::common::pagination::PaginationMeta,
    pub sessions_meta: crate::common::pagination::PaginationMeta,
    pub progress_meta: crate::common::pagination::PaginationMeta,
    pub stats: UserStatsDto,
    pub settings: LearningSettingsDto,
    pub modules: Vec<ModuleDto>,
    pub sessions: Vec<StudySessionDto>,
    pub progress: Vec<BlockProgressDto>,
}

#[derive(Serialize)]
pub struct ModuleDetails {
    pub lessons_meta: crate::common::pagination::PaginationMeta,
    pub module: ModuleDto,
    pub exam: Option<ExamDto>,
    pub decks: Vec<ModuleDeckDto>,
    pub lessons: Vec<LessonDto>,
    pub tasks: Vec<LessonTaskDto>,
}

#[derive(Serialize)]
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

#[derive(Serialize)]
pub struct UserDeckDetails {
    pub undo: Option<content::DeckUndo>,
    pub deck: UserDeckSummary,
    pub cards: Vec<CardPreview>,
    pub cards_meta: crate::common::pagination::PaginationMeta,
    pub editable: bool,
}

impl From<content::CardPreview> for CardPreview {
    fn from(model: content::CardPreview) -> Self {
        Self {
            card_id: model.card_id,
            position: model.position,
            term: model.term,
            translation: model.translation,
        }
    }
}

impl From<content::Catalog> for Catalog {
    fn from(model: content::Catalog) -> Self {
        Self {
            languages: model.languages.into_iter().map(Into::into).collect(),
            tags: model.tags.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<content::DeckDetails> for DeckDetails {
    fn from(model: content::DeckDetails) -> Self {
        Self {
            deck: model.deck.into(),
            cards_meta: model.cards_meta,
            cards: model.cards.into_iter().map(Into::into).collect(),
            tags: model.tags.into_iter().map(Into::into).collect(),
            subscriber_count: model.subscriber_count,
        }
    }
}

impl From<learning::LearnerDetails> for LearnerDetails {
    fn from(model: learning::LearnerDetails) -> Self {
        Self {
            modules_meta: model.modules_meta,
            sessions_meta: model.sessions_meta,
            progress_meta: model.progress_meta,
            stats: model.stats.into(),
            settings: model.settings.into(),
            modules: model.modules.into_iter().map(Into::into).collect(),
            sessions: model.sessions.into_iter().map(Into::into).collect(),
            progress: model.progress.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::ModuleDetails> for ModuleDetails {
    fn from(model: learning::ModuleDetails) -> Self {
        Self {
            lessons_meta: model.lessons_meta,
            module: model.module.into(),
            exam: model.exam.map(Into::into),
            decks: model.decks.into_iter().map(Into::into).collect(),
            lessons: model.lessons.into_iter().map(Into::into).collect(),
            tasks: model.tasks.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<content::UserDeckSummary> for UserDeckSummary {
    fn from(model: content::UserDeckSummary) -> Self {
        Self {
            deck_id: model.deck_id,
            title: model.title,
            creator_id: model.creator_id,
            owner_id: model.owner_id,
            parent_deck_id: model.parent_deck_id,
            source_code: model.source_code,
            target_code: model.target_code,
            is_public: model.is_public,
            card_count: model.card_count,
            subscribed: model.subscribed,
            used_in_learning: model.used_in_learning,
            creator_name: model.creator_name,
            tags: model.tags,
        }
    }
}

impl From<content::UserDeckDetails> for UserDeckDetails {
    fn from(model: content::UserDeckDetails) -> Self {
        Self {
            deck: model.deck.into(),
            cards_meta: model.cards_meta,
            cards: model.cards.into_iter().map(Into::into).collect(),
            undo: model.undo,
            editable: model.editable,
        }
    }
}

#[derive(Serialize)]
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

impl From<content::WordRow> for WordRow {
    fn from(row: content::WordRow) -> Self {
        Self {
            card_id: row.card_id,
            position: row.position,
            term: row.term,
            translation: row.translation,
            deck_id: row.deck_id,
            title: row.title,
            source_code: row.source_code,
            target_code: row.target_code,
        }
    }
}
