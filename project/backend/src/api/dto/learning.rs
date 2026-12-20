use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;

/// Read projection for `modules`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ModuleDto {
    pub module_id: u64,
    pub user_id: u64,
    pub position: u32,
    pub title: String,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
}

/// Read projection for `module_decks`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ModuleDeckDto {
    pub module_id: u64,
    pub deck_id: u64,
}

/// Read projection for `lessons`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LessonDto {
    pub lesson_id: u64,
    pub module_id: u64,
    pub position: u32,
}

/// Read projection for `exams`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ExamDto {
    pub module_id: u64,
    pub pass_threshold: Decimal,
}

/// Read projection for `lesson_tasks`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LessonTaskDto {
    pub lesson_id: u64,
    pub position: u32,
    pub block_id: u64,
}

/// Read projection for `study_sessions`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct StudySessionDto {
    pub session_id: u64,
    pub user_id: u64,
    pub lesson_id: Option<u64>,
    pub exam_module_id: Option<u64>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub passed: Option<bool>,
}

/// Read projection for `answers`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AnswerDto {
    pub session_id: u64,
    pub sequence_no: u32,
    pub block_id: u64,
    pub response_text: Option<String>,
    pub elapsed_sec: Decimal,
    pub is_correct: bool,
    pub quality: Decimal,
    pub weight_used: Decimal,
    pub answered_at: DateTime<Utc>,
}

/// Read projection for `user_stats`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct UserStatsDto {
    pub user_id: u64,
    pub exam_streak: u32,
    pub max_exam_streak: u32,
    pub day_streak: u32,
    pub max_day_streak: u32,
    pub skips_left: u32,
    pub last_activity_date: Option<NaiveDate>,
}

/// Read projection for `learning_settings`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LearningSettingsDto {
    pub user_id: u64,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
    pub pass_threshold: Decimal,
}

/// Read projection for `block_progress`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct BlockProgressDto {
    pub user_id: u64,
    pub block_id: u64,
    pub state: String,
    pub current_weight: Decimal,
    pub ease_factor: Option<Decimal>,
    pub cycle_count: Option<u32>,
    pub interval_days: Option<u32>,
    pub due_date: Option<NaiveDate>,
}
use serde::Deserialize;

#[derive(Debug, Clone, Serialize)]
pub struct ModulePreview {
    pub deck_id: u64,
    pub deck_title: String,
    pub meaning_count: usize,
    pub iterations: usize,
    pub avg_time_sec: f64,
    pub max_answer_seconds: f64,
    pub pass_threshold: f64,
    pub estimated_seconds: u64,
    pub lesson_sizes: Vec<usize>,
    pub exam_size: usize,
}

#[derive(Debug, Deserialize)]
pub struct StartModuleInput { pub deck_id: u64 }

#[derive(Debug, Clone, Serialize)]
pub struct StartedModule { pub module_id: u64, #[serde(flatten)] pub preview: ModulePreview }

#[derive(Debug, Clone, Serialize)]
pub struct LearnerModule {
    pub module_id: u64,
    pub title: String,
    pub lessons: Vec<LearnerLessonSummary>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LearnerLessonSummary {
    pub lesson_id: u64,
    pub position: u32,
    pub task_count: i64,
    pub completed: bool,
    pub is_available: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerLesson {
    pub module_id: u64,
    pub module_title: String,
    pub source_code: String,
    pub target_code: String,
    pub lesson_id: u64,
    pub position: u32,
    pub lesson_count: usize,
    pub completed: bool,
    pub answered_positions: Vec<u32>,
    pub tasks: Vec<LearnerTask>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonPreview {
    pub module_id: u64,
    pub module_title: String,
    pub lesson_id: u64,
    pub position: u32,
    pub lesson_count: usize,
    pub source_code: String,
    pub target_code: String,
    pub words: Vec<LessonPreviewWord>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LessonPreviewWord { pub term: String, pub translation: String }

#[derive(Debug, Clone, Serialize)]
pub struct LearningHistory { pub module_id: u64, pub sessions: Vec<LearningHistorySession> }

#[derive(Debug, Clone, Serialize)]
pub struct LearningHistorySession {
    pub session_id: u64,
    pub lesson_position: u32,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub answers: Vec<LearningHistoryAnswer>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearningHistoryAnswer {
    pub sequence_no: u32,
    pub term: String,
    pub response_text: Option<String>,
    pub correct_answer: String,
    pub is_correct: bool,
    pub elapsed_sec: f64,
    pub quality: f64,
    pub weight_used: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerTask {
    pub position: u32,
    pub block_id: u64,
    pub term: String,
    pub exercise_type: String,
    pub prompt: String,
    pub audio_text: Option<String>,
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerTaskAnswer {
    pub correct_answer: String,
    pub is_correct: bool,
}

#[derive(Debug, Deserialize)]
pub struct SubmitLessonAnswer {
    pub response_text: String,
    pub elapsed_sec: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerTaskDiagnostics {
    pub correct_answer: String,
    pub is_correct: bool,
    pub elapsed_sec: f64,
    pub quality: f64,
    pub weight_used: f64,
}

#[derive(Debug, Serialize)]
pub struct LessonResult {
    pub correct: i64,
    pub incorrect: i64,
}
