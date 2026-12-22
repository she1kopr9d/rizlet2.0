use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize)]
pub struct Overview {
    pub period_days: u32,
    pub users_total: i64,
    pub users_active: i64,
    pub users_new: i64,
    pub answers_total: i64,
    pub sessions_total: i64,
    pub accuracy_percent: f64,
    pub average_answer_seconds: f64,
    pub correct_answer_seconds: f64,
    pub incorrect_answer_seconds: f64,
    pub average_weight_used: f64,
    pub decks_total: i64,
    pub cards_total: i64,
    pub daily: Vec<DailyOverview>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DailyOverview {
    pub date: NaiveDate,
    pub answers: i64,
    pub correct: i64,
    pub average_answer_seconds: Option<f64>,
    pub correct_answer_seconds: Option<f64>,
    pub incorrect_answer_seconds: Option<f64>,
    pub average_weight_used: Option<f64>,
    pub active_users: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserSummary {
    pub id: u64,
    pub username: String,
    pub display_name: String,
    pub created_at: DateTime<Utc>,
    pub answers: i64,
    pub correct: i64,
    pub sessions: i64,
    pub average_answer_seconds: Option<f64>,
    pub correct_answer_seconds: Option<f64>,
    pub incorrect_answer_seconds: Option<f64>,
    pub average_weight_used: Option<f64>,
    pub last_activity_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserDaily {
    pub date: NaiveDate,
    pub answers: i64,
    pub correct: i64,
    pub average_answer_seconds: Option<f64>,
    pub correct_answer_seconds: Option<f64>,
    pub incorrect_answer_seconds: Option<f64>,
    pub average_weight_used: Option<f64>,
    pub sessions: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DifficultCard {
    pub card_id: u64,
    pub label: String,
    pub attempts: i64,
    pub errors: i64,
    pub average_answer_seconds: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct UserDetail {
    pub difficult_cards_meta: crate::common::pagination::PaginationMeta,
    pub user: UserSummary,
    pub period_days: u32,
    pub daily: Vec<UserDaily>,
    pub difficult_cards: Vec<DifficultCard>,
}

#[derive(Debug, Serialize)]
pub struct ResearchSummary {
    pub period_days: u32,
    pub daily: Vec<ResearchDaily>,
    pub users: Vec<UserResearchPoint>,
    pub answer_points: Vec<ResearchAnswerPoint>,
}

#[derive(Debug, Serialize)]
pub struct ResearchDaily {
    pub date: NaiveDate,
    pub lessons: i64,
    pub sessions: i64,
    pub passed_exams: i64,
    pub answers: i64,
    pub correct: i64,
    pub average_answer_seconds: Option<f64>,
    pub average_weight_used: Option<f64>,
    pub average_quality: Option<f64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserResearchPoint {
    pub user_id: u64,
    pub username: String,
    pub lessons: i64,
    pub sessions: i64,
    pub answers: i64,
    pub correct: i64,
    pub average_weight_used: Option<f64>,
    pub average_answer_seconds: Option<f64>,
    pub average_quality: Option<f64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ResearchAnswerPoint {
    pub answered_at: DateTime<Utc>,
    pub elapsed_seconds: f64,
    pub weight: f64,
    pub quality: f64,
    pub is_correct: bool,
}
