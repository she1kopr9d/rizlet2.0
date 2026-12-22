use crate::{models::learning, services::learning as study};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct ModuleDto {
    pub module_id: u64,
    pub user_id: u64,
    pub position: u32,
    pub title: String,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModuleDeckDto {
    pub module_id: u64,
    pub deck_id: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonDto {
    pub lesson_id: u64,
    pub module_id: u64,
    pub position: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExamDto {
    pub module_id: u64,
    pub pass_threshold: Decimal,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonTaskDto {
    pub lesson_id: u64,
    pub position: u32,
    pub block_id: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StudySessionDto {
    pub session_id: u64,
    pub user_id: u64,
    pub lesson_id: Option<u64>,
    pub exam_module_id: Option<u64>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub passed: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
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

#[derive(Debug, Clone, Serialize)]
pub struct UserStatsDto {
    pub user_id: u64,
    pub exam_streak: u32,
    pub max_exam_streak: u32,
    pub day_streak: u32,
    pub max_day_streak: u32,
    pub skips_left: u32,
    pub last_activity_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearningSettingsDto {
    pub user_id: u64,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u32,
    pub pass_threshold: Decimal,
}

#[derive(Debug, Clone, Serialize)]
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
pub struct StartModuleInput {
    pub deck_id: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StartedModule {
    pub module_id: u64,
    #[serde(flatten)]
    pub preview: ModulePreview,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerModule {
    pub lessons_meta: crate::common::pagination::PaginationMeta,
    pub completed_lessons: i64,
    pub next_lesson: Option<LearnerLessonSummary>,
    pub module_id: u64,
    pub title: String,
    pub lessons: Vec<LearnerLessonSummary>,
}

#[derive(Debug, Clone, Serialize)]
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

#[derive(Debug, Clone, Serialize)]
pub struct LessonPreviewWord {
    pub term: String,
    pub translation: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearningHistory {
    pub sessions_meta: crate::common::pagination::PaginationMeta,
    pub exam_attempts_meta: crate::common::pagination::PaginationMeta,
    pub module_id: u64,
    pub sessions: Vec<LearningHistorySession>,
    pub exam_attempts: Vec<ExamAttemptHistory>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExamAttemptHistory {
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub result: ExamFinished,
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
    pub exercise_type: String,
    pub prompt: String,
    pub audio_text: Option<String>,
    pub choices: Vec<LearnerChoice>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerChoice {
    pub id: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerTaskAnswer {
    pub correct_answer: String,
    pub is_correct: bool,
    pub progress_state: String,
}

#[derive(Debug, Deserialize)]
pub struct SubmitLessonAnswer {
    #[serde(default)]
    pub response_text: String,
    #[serde(default)]
    pub choice_id: Option<u64>,
    pub elapsed_sec: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnerTaskDiagnostics {
    pub correct_answer: String,
    pub is_correct: bool,
    pub elapsed_sec: f64,
    pub quality: f64,
    pub weight_used: f64,
    pub progress_state: String,
}

#[derive(Debug, Serialize)]
pub struct LessonResult {
    pub correct: i64,
    pub incorrect: i64,
}

impl From<learning::Module> for ModuleDto {
    fn from(model: learning::Module) -> Self {
        Self {
            module_id: model.module_id,
            user_id: model.user_id,
            position: model.position,
            title: model.title,
            avg_time_sec: model.avg_time_sec,
            time_factor: model.time_factor,
            iterations: model.iterations,
        }
    }
}

impl From<learning::ModuleDeck> for ModuleDeckDto {
    fn from(model: learning::ModuleDeck) -> Self {
        Self {
            module_id: model.module_id,
            deck_id: model.deck_id,
        }
    }
}

impl From<learning::Lesson> for LessonDto {
    fn from(model: learning::Lesson) -> Self {
        Self {
            lesson_id: model.lesson_id,
            module_id: model.module_id,
            position: model.position,
        }
    }
}

impl From<learning::Exam> for ExamDto {
    fn from(model: learning::Exam) -> Self {
        Self {
            module_id: model.module_id,
            pass_threshold: model.pass_threshold,
        }
    }
}

impl From<learning::LessonTask> for LessonTaskDto {
    fn from(model: learning::LessonTask) -> Self {
        Self {
            lesson_id: model.lesson_id,
            position: model.position,
            block_id: model.block_id,
        }
    }
}

impl From<learning::StudySession> for StudySessionDto {
    fn from(model: learning::StudySession) -> Self {
        Self {
            session_id: model.session_id,
            user_id: model.user_id,
            lesson_id: model.lesson_id,
            exam_module_id: model.exam_module_id,
            started_at: model.started_at,
            finished_at: model.finished_at,
            passed: model.passed,
        }
    }
}

impl From<learning::Answer> for AnswerDto {
    fn from(model: learning::Answer) -> Self {
        Self {
            session_id: model.session_id,
            sequence_no: model.sequence_no,
            block_id: model.block_id,
            response_text: model.response_text,
            elapsed_sec: model.elapsed_sec,
            is_correct: model.is_correct,
            quality: model.quality,
            weight_used: model.weight_used,
            answered_at: model.answered_at,
        }
    }
}

impl From<learning::UserStats> for UserStatsDto {
    fn from(model: learning::UserStats) -> Self {
        Self {
            user_id: model.user_id,
            exam_streak: model.exam_streak,
            max_exam_streak: model.max_exam_streak,
            day_streak: model.day_streak,
            max_day_streak: model.max_day_streak,
            skips_left: model.skips_left,
            last_activity_date: model.last_activity_date,
        }
    }
}

impl From<learning::LearningSettings> for LearningSettingsDto {
    fn from(model: learning::LearningSettings) -> Self {
        Self {
            user_id: model.user_id,
            avg_time_sec: model.avg_time_sec,
            time_factor: model.time_factor,
            iterations: model.iterations,
            pass_threshold: model.pass_threshold,
        }
    }
}

impl From<learning::BlockProgress> for BlockProgressDto {
    fn from(model: learning::BlockProgress) -> Self {
        Self {
            user_id: model.user_id,
            block_id: model.block_id,
            state: model.state,
            current_weight: model.current_weight,
            ease_factor: model.ease_factor,
            cycle_count: model.cycle_count,
            interval_days: model.interval_days,
            due_date: model.due_date,
        }
    }
}

impl From<learning::LearnerModule> for LearnerModule {
    fn from(model: learning::LearnerModule) -> Self {
        Self {
            lessons_meta: model.lessons_meta,
            completed_lessons: model.completed_lessons,
            next_lesson: model.next_lesson.map(Into::into),
            module_id: model.module_id,
            title: model.title,
            lessons: model.lessons.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::LearnerLessonSummary> for LearnerLessonSummary {
    fn from(model: learning::LearnerLessonSummary) -> Self {
        Self {
            lesson_id: model.lesson_id,
            position: model.position,
            task_count: model.task_count,
            completed: model.completed,
            is_available: model.is_available,
        }
    }
}

impl From<learning::LearnerLesson> for LearnerLesson {
    fn from(model: learning::LearnerLesson) -> Self {
        Self {
            module_id: model.module_id,
            module_title: model.module_title,
            source_code: model.source_code,
            target_code: model.target_code,
            lesson_id: model.lesson_id,
            position: model.position,
            lesson_count: model.lesson_count,
            completed: model.completed,
            answered_positions: model.answered_positions,
            tasks: model.tasks.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::LessonPreview> for LessonPreview {
    fn from(model: learning::LessonPreview) -> Self {
        Self {
            module_id: model.module_id,
            module_title: model.module_title,
            lesson_id: model.lesson_id,
            position: model.position,
            lesson_count: model.lesson_count,
            source_code: model.source_code,
            target_code: model.target_code,
            words_meta: model.words_meta,
            words: model.words.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::LessonPreviewWord> for LessonPreviewWord {
    fn from(model: learning::LessonPreviewWord) -> Self {
        Self {
            term: model.term,
            translation: model.translation,
        }
    }
}

impl From<learning::LearningHistory> for LearningHistory {
    fn from(model: learning::LearningHistory) -> Self {
        Self {
            sessions_meta: model.sessions_meta,
            exam_attempts_meta: model.exam_attempts_meta,
            module_id: model.module_id,
            sessions: model.sessions.into_iter().map(Into::into).collect(),
            exam_attempts: model.exam_attempts.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::ExamAttemptHistory> for ExamAttemptHistory {
    fn from(model: learning::ExamAttemptHistory) -> Self {
        Self {
            started_at: model.started_at,
            finished_at: model.finished_at,
            result: model.result.into(),
        }
    }
}

impl From<learning::ExamFinished> for ExamFinished {
    fn from(model: learning::ExamFinished) -> Self {
        Self {
            session_id: model.session_id,
            score: model.score,
            passed: model.passed,
            pass_threshold: model.pass_threshold,
            correct: model.correct,
            total: model.total,
            due_date: model.due_date,
            answers: model.answers.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::ExamAnswerDetail> for ExamAnswerDetail {
    fn from(model: learning::ExamAnswerDetail) -> Self {
        Self {
            sequence_no: model.sequence_no,
            term: model.term,
            response_text: model.response_text,
            correct_answer: model.correct_answer,
            is_correct: model.is_correct,
            elapsed_sec: model.elapsed_sec,
            quality: model.quality,
        }
    }
}

impl From<learning::LearningHistorySession> for LearningHistorySession {
    fn from(model: learning::LearningHistorySession) -> Self {
        Self {
            session_id: model.session_id,
            lesson_position: model.lesson_position,
            started_at: model.started_at,
            finished_at: model.finished_at,
            answers: model.answers.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::LearningHistoryAnswer> for LearningHistoryAnswer {
    fn from(model: learning::LearningHistoryAnswer) -> Self {
        Self {
            sequence_no: model.sequence_no,
            term: model.term,
            response_text: model.response_text,
            correct_answer: model.correct_answer,
            is_correct: model.is_correct,
            elapsed_sec: model.elapsed_sec,
            quality: model.quality,
            weight_used: model.weight_used,
        }
    }
}

impl From<learning::LearnerTask> for LearnerTask {
    fn from(model: learning::LearnerTask) -> Self {
        Self {
            position: model.position,
            block_id: model.block_id,
            exercise_type: model.exercise_type,
            prompt: model.prompt,
            audio_text: model.audio_text,
            choices: model.choices.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<learning::LearnerChoice> for LearnerChoice {
    fn from(model: learning::LearnerChoice) -> Self {
        Self {
            id: model.id,
            text: model.text,
        }
    }
}

impl From<learning::LessonResult> for LessonResult {
    fn from(model: learning::LessonResult) -> Self {
        Self {
            correct: model.correct,
            incorrect: model.incorrect,
        }
    }
}

impl From<study::ModulePreview> for ModulePreview {
    fn from(model: study::ModulePreview) -> Self {
        Self {
            deck_id: model.deck_id,
            deck_title: model.deck_title,
            meaning_count: model.meaning_count,
            iterations: model.iterations,
            avg_time_sec: model.avg_time_sec,
            max_answer_seconds: model.max_answer_seconds,
            pass_threshold: model.pass_threshold,
            estimated_seconds: model.estimated_seconds,
            lesson_sizes: model.lesson_sizes,
            exam_size: model.exam_size,
        }
    }
}

impl From<study::StartedModule> for StartedModule {
    fn from(model: study::StartedModule) -> Self {
        Self {
            module_id: model.module_id,
            preview: model.preview.into(),
        }
    }
}

#[derive(Serialize)]
pub struct ModuleProgress {
    pub module_id: u64,
    pub title: String,
    pub lesson_count: i64,
    pub completed_lessons: i64,
    pub next_position: Option<u32>,
}
impl From<learning::ModuleProgress> for ModuleProgress {
    fn from(value: learning::ModuleProgress) -> Self {
        let learning::ModuleProgress {
            module_id,
            title,
            lesson_count,
            completed_lessons,
            next_position,
        } = value;
        Self {
            module_id,
            title,
            lesson_count,
            completed_lessons,
            next_position,
        }
    }
}
