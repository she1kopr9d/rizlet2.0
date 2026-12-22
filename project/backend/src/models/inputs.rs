use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Deserialize;
#[derive(Deserialize)]
pub struct TagInput {
    pub slug: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct DeckInput {
    #[serde(alias = "owner_id")]
    pub creator_id: u64,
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
    pub last_activity_date: Option<NaiveDate>,
}

#[derive(Deserialize)]
pub struct SettingsInput {
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
    pub pass_threshold: Decimal,
}

#[derive(Deserialize)]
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

#[derive(Deserialize)]
pub struct UserCardInput {
    pub term: String,
    pub translation: String,
}

#[derive(Deserialize)]
pub struct UserCardsInput {
    pub cards: Vec<UserCardInput>,
}

#[derive(Deserialize)]
pub struct UserTagInput {
    pub tag: String,
}

#[derive(Deserialize)]
pub struct UserDeckUpdate {
    pub title: String,
    pub source_code: String,
    pub target_code: String,
    pub is_public: bool,
}

#[derive(Deserialize)]
pub struct CatalogFilter {
    pub q: Option<String>,
    pub source: Option<String>,
    pub target: Option<String>,
    pub tag: Option<String>,
    pub sort: Option<String>,
}
