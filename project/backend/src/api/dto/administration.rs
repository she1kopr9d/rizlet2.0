use super::{content::*, learning::*};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct TagInput {
    pub slug: String,
    pub name: String,
}
#[derive(Deserialize)]
pub struct DeckInput {
    pub owner_id: u64,
    pub source_code: String,
    pub target_code: String,
    pub title: String,
    pub is_public: bool,
}
#[derive(Deserialize)]
pub struct CardInput {
    pub term: String,
    pub translation: String,
}
#[derive(Deserialize)]
pub struct StatsInput {
    pub exam_streak: u32,
    pub max_exam_streak: u32,
    pub day_streak: u32,
    pub max_day_streak: u32,
    pub skips_left: u32,
    pub last_activity_date: Option<chrono::NaiveDate>,
}
#[derive(Deserialize)]
pub struct SettingsInput {
    pub avg_time_sec: rust_decimal::Decimal,
    pub time_factor: rust_decimal::Decimal,
    pub iterations: u32,
    pub pass_threshold: rust_decimal::Decimal,
}

#[derive(Serialize)]
pub struct Catalog {
    pub languages: Vec<LanguageDto>,
    pub tags: Vec<TagDto>,
}
#[derive(Serialize, sqlx::FromRow)]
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
    pub tags: Vec<TagDto>,
    pub subscriber_count: i64,
}
#[derive(Serialize)]
pub struct LearnerDetails {
    pub stats: UserStatsDto,
    pub settings: LearningSettingsDto,
    pub modules: Vec<ModuleDto>,
    pub sessions: Vec<StudySessionDto>,
    pub progress: Vec<BlockProgressDto>,
}
#[derive(Serialize)]
pub struct ModuleDetails {
    pub module: ModuleDto,
    pub exam: Option<ExamDto>,
    pub decks: Vec<ModuleDeckDto>,
    pub lessons: Vec<LessonDto>,
    pub tasks: Vec<LessonTaskDto>,
}

#[derive(serde::Deserialize)]
pub struct UserDeckInput {
    pub title: String,
    pub source_code: String,
    pub target_code: String,
    pub is_public: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub cards: Vec<UserCardInput>,
}
#[derive(serde::Deserialize)]
pub struct UserCardInput { pub term: String, pub translation: String }
#[derive(serde::Deserialize)]
pub struct UserCardsInput { pub cards: Vec<UserCardInput> }
#[derive(serde::Deserialize)]
pub struct UserTagInput { pub tag: String }
#[derive(serde::Deserialize)]
pub struct UserDeckUpdate { pub title: String, pub source_code: String, pub target_code: String, pub is_public: bool }
#[derive(serde::Serialize, sqlx::FromRow)]
pub struct UserDeckSummary {
    pub deck_id:u64, pub title:String, pub creator_id:u64, pub owner_id:u64, pub parent_deck_id:Option<u64>,
    pub source_code:String, pub target_code:String, pub is_public:bool,
    pub card_count:i64, pub subscribed:bool, pub used_in_learning:bool,
    pub creator_name:String, pub tags:String,
}
#[derive(serde::Serialize)]
pub struct UserDeckDetails { pub deck:UserDeckSummary, pub cards:Vec<CardPreview>, pub editable:bool }
#[derive(serde::Deserialize)]
pub struct CatalogFilter {
    pub q:Option<String>, pub source:Option<String>, pub target:Option<String>,
    pub tag:Option<String>, pub sort:Option<String>,
}
