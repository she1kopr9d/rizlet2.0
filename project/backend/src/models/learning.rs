use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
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

#[derive(Clone, Copy, Debug)]
pub struct ExerciseDefinition {
    pub exercise_type: ExerciseType,
    pub verification: VerificationStrategy,
}

/// Creates the matching question format and server-side answer strategy.
pub struct ExerciseFactory;

impl ExerciseFactory {
    pub fn create(
        position: u32,
        term_code: &str,
        translation_code: &str,
        legacy: bool,
    ) -> ExerciseDefinition {
        let exercise_type =
            ExerciseType::for_position(position, term_code, translation_code, legacy);
        Self::for_type(exercise_type)
    }

    pub fn for_type(exercise_type: ExerciseType) -> ExerciseDefinition {
        let verification = match exercise_type {
            ExerciseType::ChooseTerm | ExerciseType::ChooseTranslation => {
                VerificationStrategy::ChoiceId
            }
            _ => VerificationStrategy::NormalizedText,
        };
        ExerciseDefinition {
            exercise_type,
            verification,
        }
    }
}

impl ExerciseType {
    pub fn write_fallback(self) -> Self {
        match self {
            Self::ChooseTerm => Self::WriteTerm,
            Self::ChooseTranslation => Self::WriteTranslation,
            other => other,
        }
    }

    pub fn for_position(
        position: u32,
        term_code: &str,
        translation_code: &str,
        legacy: bool,
    ) -> Self {
        let term_first = !legacy || term_code.eq_ignore_ascii_case("en");
        match position.saturating_sub(1) % 5 {
            0 if term_first => Self::WriteTerm,
            0 => Self::WriteTranslation,
            1 if term_first => Self::WriteTranslation,
            1 => Self::WriteTerm,
            2 if term_first => Self::ChooseTerm,
            2 => Self::ChooseTranslation,
            3 if term_first => Self::ChooseTranslation,
            3 => Self::ChooseTerm,
            4 if !legacy => Self::ListenTerm,
            4 if translation_code.eq_ignore_ascii_case("ru") => Self::WriteTranslation,
            4 => Self::ListenTranslation,
            _ => unreachable!(),
        }
    }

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

#[cfg(test)]
mod tests {
    use super::{ExerciseFactory, ExerciseType, VerificationStrategy};

    #[test]
    fn exercise_factory_pairs_choice_views_with_id_verification() {
        let definition = ExerciseFactory::create(3, "it", "ru", false);
        assert_eq!(definition.exercise_type, ExerciseType::ChooseTerm);
        assert_eq!(definition.verification, VerificationStrategy::ChoiceId);
        let fallback = ExerciseFactory::for_type(definition.exercise_type.write_fallback());
        assert_eq!(fallback.exercise_type, ExerciseType::WriteTerm);
        assert_eq!(fallback.verification, VerificationStrategy::NormalizedText);
    }

    #[test]
    fn new_lessons_prompt_for_the_term_first_and_listen_to_it() {
        for (term_code, translation_code) in [("it", "ru"), ("ru", "it"), ("en", "ru")] {
            let modes = (1..=6)
                .map(|position| {
                    ExerciseType::for_position(position, term_code, translation_code, false)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                modes,
                [
                    ExerciseType::WriteTerm,
                    ExerciseType::WriteTranslation,
                    ExerciseType::ChooseTerm,
                    ExerciseType::ChooseTranslation,
                    ExerciseType::ListenTerm,
                    ExerciseType::WriteTerm,
                ]
            );
        }
        assert_eq!(
            ExerciseType::WriteTerm.correct_answer("mela", "яблоко"),
            "mela"
        );
        assert_eq!(
            ExerciseType::ListenTerm.correct_answer("mela", "яблоко"),
            "mela"
        );
    }

    #[test]
    fn old_sessions_keep_the_modes_used_to_record_their_answers() {
        assert_eq!(
            ExerciseType::for_position(1, "it", "ru", true),
            ExerciseType::WriteTranslation
        );
        assert_eq!(
            ExerciseType::for_position(5, "it", "ru", true),
            ExerciseType::WriteTranslation
        );
        assert_eq!(
            ExerciseType::for_position(5, "ru", "it", true),
            ExerciseType::ListenTranslation
        );
        assert_eq!(
            ExerciseType::for_position(1, "en", "ru", true),
            ExerciseType::WriteTerm
        );
    }
}
