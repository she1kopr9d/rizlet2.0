use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::FromRow;

/// Read projection for `modules`.
#[derive(Debug, FromRow)]
pub struct Module {
    pub module_id: u64,
    pub user_id: u64,
    pub position: u32,
    pub title: String,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
}

/// Read projection for `module_decks`.
#[derive(Debug, FromRow)]
pub struct ModuleDeck {
    pub module_id: u64,
    pub deck_id: u64,
}

/// Read projection for `lessons`.
#[derive(Debug, FromRow)]
pub struct Lesson {
    pub lesson_id: u64,
    pub module_id: u64,
    pub position: u32,
}

/// Read projection for `exams`.
#[derive(Debug, FromRow)]
pub struct Exam {
    pub module_id: u64,
    pub pass_threshold: Decimal,
}

/// Read projection for `lesson_tasks`.
#[derive(Debug, FromRow)]
pub struct LessonTask {
    pub lesson_id: u64,
    pub position: u32,
    pub block_id: u64,
}

/// Read projection for `study_sessions`.
#[derive(Debug, FromRow)]
pub struct StudySession {
    pub session_id: u64,
    pub user_id: u64,
    pub lesson_id: Option<u64>,
    pub exam_module_id: Option<u64>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub passed: Option<bool>,
}

/// Read projection for `answers`.
#[derive(Debug, FromRow)]
pub struct Answer {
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
#[derive(Debug, FromRow)]
pub struct UserStats {
    pub user_id: u64,
    pub exam_streak: u32,
    pub max_exam_streak: u32,
    pub day_streak: u32,
    pub max_day_streak: u32,
    pub skips_left: u32,
    pub last_activity_date: Option<NaiveDate>,
}

/// Read projection for `learning_settings`.
#[derive(Debug, FromRow)]
pub struct LearningSettings {
    pub user_id: u64,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
    pub pass_threshold: Decimal,
}

/// Read projection for `block_progress`.
#[derive(Debug, FromRow)]
pub struct BlockProgress {
    pub user_id: u64,
    pub block_id: u64,
    pub state: String,
    pub current_weight: Decimal,
    pub ease_factor: Option<Decimal>,
    pub cycle_count: Option<u32>,
    pub interval_days: Option<u32>,
    pub due_date: Option<NaiveDate>,
}

#[derive(Debug)]
pub struct LearnerModule {
    pub module_id: u64,
    pub title: String,
    pub lessons: Vec<LearnerLessonSummary>,
}

#[derive(Debug, FromRow)]
pub struct LearnerLessonSummary {
    pub lesson_id: u64,
    pub position: u32,
    pub task_count: i64,
    pub completed: bool,
    pub is_available: bool,
}

#[derive(Debug)]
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

#[derive(Debug)]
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

#[derive(Debug, FromRow)]
pub struct LessonPreviewWord {
    pub term: String,
    pub translation: String,
}

#[derive(Debug)]
pub struct LearningHistory {
    pub module_id: u64,
    pub sessions: Vec<LearningHistorySession>,
}

#[derive(Debug)]
pub struct LearningHistorySession {
    pub session_id: u64,
    pub lesson_position: u32,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub answers: Vec<LearningHistoryAnswer>,
}

#[derive(Debug)]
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

#[derive(Debug)]
pub struct LearnerTask {
    pub position: u32,
    pub block_id: u64,
    pub term: String,
    pub exercise_type: String,
    pub prompt: String,
    pub audio_text: Option<String>,
    pub choices: Vec<String>,
}

#[derive(Debug)]
pub struct LessonResult {
    pub correct: i64,
    pub incorrect: i64,
}

#[derive(Debug)]
pub struct LearnerDetails {
    pub stats: UserStats,
    pub settings: LearningSettings,
    pub modules: Vec<Module>,
    pub sessions: Vec<StudySession>,
    pub progress: Vec<BlockProgress>,
}

#[derive(Debug)]
pub struct ModuleDetails {
    pub module: Module,
    pub exam: Option<Exam>,
    pub decks: Vec<ModuleDeck>,
    pub lessons: Vec<Lesson>,
    pub tasks: Vec<LessonTask>,
}

#[derive(FromRow)]
pub struct LearnerModuleLesson {
    pub module_id: u64,
    pub title: String,
    pub lesson_id: Option<u64>,
    pub position: Option<u32>,
    pub task_count: Option<i64>,
    pub completed: Option<bool>,
    pub is_available: Option<bool>,
}

#[derive(FromRow)]
pub struct LessonAnswerHistory {
    pub sequence_no: u32,
    pub response_text: Option<String>,
    pub term: String,
    pub translation: String,
    pub source_code: String,
    pub target_code: String,
    pub is_correct: bool,
    pub elapsed_sec: Decimal,
    pub quality: Decimal,
    pub weight_used: Decimal,
}

pub struct LessonAnswer<'a> {
    pub user_id: u64,
    pub lesson_id: u64,
    pub position: u32,
    pub block_id: u64,
    pub response_text: &'a str,
    pub elapsed_sec: f64,
    pub is_correct: bool,
    pub quality: f64,
    pub weight_used: f64,
}

pub struct NewModule<'a> {
    pub user_id: u64,
    pub title: &'a str,
    pub deck_id: u64,
    pub avg_time_sec: f64,
    pub time_factor: f64,
    pub iterations: usize,
    pub task_blocks: &'a [u64],
    pub meanings: &'a [u64],
    pub lesson_sizes: &'a [usize],
}
