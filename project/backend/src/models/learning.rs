use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::FromRow;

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

#[derive(Debug, FromRow)]
pub struct ModuleDeck {
    pub module_id: u64,
    pub deck_id: u64,
}

#[derive(Debug, FromRow)]
pub struct Lesson {
    pub lesson_id: u64,
    pub module_id: u64,
    pub position: u32,
}

#[derive(Debug, FromRow)]
pub struct Exam {
    pub module_id: u64,
    pub pass_threshold: Decimal,
}

#[derive(Debug, FromRow)]
pub struct LessonTask {
    pub lesson_id: u64,
    pub position: u32,
    pub block_id: u64,
}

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

#[derive(Debug, FromRow)]
pub struct LearningSettings {
    pub user_id: u64,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
    pub pass_threshold: Decimal,
}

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
    pub lessons_meta: crate::common::pagination::PaginationMeta,
    pub completed_lessons: i64,
    pub next_lesson: Option<LearnerLessonSummary>,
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
    pub words_meta: crate::common::pagination::PaginationMeta,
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
    pub sessions_meta: crate::common::pagination::PaginationMeta,
    pub exam_attempts_meta: crate::common::pagination::PaginationMeta,
    pub module_id: u64,
    pub sessions: Vec<LearningHistorySession>,
    pub exam_attempts: Vec<ExamAttemptHistory>,
}

#[derive(Debug, Serialize)]
pub struct ExamState {
    pub module_id: u64,
    pub module_title: String,
    pub pass_threshold: f64,
    pub lesson_count: usize,
    pub completed_lesson_count: usize,
    pub can_start: bool,
    pub is_passed: bool,
    pub attempt: Option<ExamAttempt>,
    pub latest_result: Option<ExamFinished>,
}

#[derive(Debug, Serialize)]
pub struct ExamAttempt {
    pub session_id: u64,
    pub tasks: Vec<ExamTask>,
    pub answered_positions: Vec<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExamTask {
    pub position: u32,
    pub block_id: u64,
    pub prompt: String,
    #[serde(skip_serializing)]
    pub correct_answer: String,
}

#[derive(Debug, Serialize)]
pub struct ExamAnswerOutcome {
    pub correct_answer: String,
    pub is_correct: bool,
    pub elapsed_sec: f64,
    pub quality: f64,
    pub newly_finished: bool,
    pub result: Option<ExamFinished>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExamFinished {
    pub session_id: u64,
    pub score: f64,
    pub passed: bool,
    pub pass_threshold: f64,
    pub correct: usize,
    pub total: usize,
    pub due_date: Option<NaiveDate>,
    pub answers: Vec<ExamAnswerDetail>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExamAnswerDetail {
    pub sequence_no: u32,
    pub term: String,
    pub response_text: String,
    pub correct_answer: String,
    pub is_correct: bool,
    pub elapsed_sec: f64,
    pub quality: f64,
}

#[derive(Debug, Clone)]
pub struct ExamAttemptHistory {
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub result: ExamFinished,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewQueueItem {
    pub block_id: u64,
    pub prompt: String,
    pub source_code: String,
    pub target_code: String,
    pub state: String,
    pub interval_days: u32,
    pub due_date: NaiveDate,
}

#[derive(Debug, Serialize)]
pub struct ReviewAnswerOutcome {
    pub block_id: u64,
    pub prompt: String,
    pub response_text: String,
    pub correct_answer: String,
    pub is_correct: bool,
    pub quality: f64,
    pub old_interval_days: u32,
    pub new_interval_days: u32,
    pub due_date: NaiveDate,
    pub state: String,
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
    pub exercise_type: String,
    pub prompt: String,
    pub audio_text: Option<String>,
    pub choices: Vec<LearnerChoice>,
}

#[derive(Debug, Clone)]
pub struct LearnerChoice {
    pub id: u64,
    pub text: String,
}

#[derive(Debug)]
pub struct LessonResult {
    pub correct: i64,
    pub incorrect: i64,
}

#[derive(Debug)]
pub struct LearnerDetails {
    pub modules_meta: crate::common::pagination::PaginationMeta,
    pub sessions_meta: crate::common::pagination::PaginationMeta,
    pub progress_meta: crate::common::pagination::PaginationMeta,
    pub stats: UserStats,
    pub settings: LearningSettings,
    pub modules: Vec<Module>,
    pub sessions: Vec<StudySession>,
    pub progress: Vec<BlockProgress>,
}

#[derive(Debug)]
pub struct ModuleDetails {
    pub lessons_meta: crate::common::pagination::PaginationMeta,
    pub module: Module,
    pub exam: Option<Exam>,
    pub decks: Vec<ModuleDeck>,
    pub lessons: Vec<Lesson>,
    pub tasks: Vec<LessonTask>,
}

#[derive(FromRow)]
pub struct ModuleProgress {
    pub module_id: u64,
    pub title: String,
    pub lesson_count: i64,
    pub completed_lessons: i64,
    pub next_position: Option<u32>,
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
    pub legacy_exercises: bool,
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExerciseType {
    WriteTerm,
    WriteTranslation,
    ChooseTerm,
    ChooseTranslation,
    ListenTerm,
    ListenTranslation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerificationStrategy {
    NormalizedText,
    ChoiceId,
}

impl ExerciseType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WriteTerm => "write_target_to_source",
            Self::WriteTranslation => "write_source_to_target",
            Self::ChooseTerm => "choice_target_to_source",
            Self::ChooseTranslation => "choice_source_to_target",
            Self::ListenTerm => "listen_source",
            Self::ListenTranslation => "listen_target",
        }
    }

    pub fn correct_answer<'a>(self, term: &'a str, translation: &'a str) -> &'a str {
        match self {
            Self::WriteTerm | Self::ChooseTerm | Self::ListenTerm => term,
            Self::WriteTranslation | Self::ChooseTranslation | Self::ListenTranslation => {
                translation
            }
        }
    }
}
