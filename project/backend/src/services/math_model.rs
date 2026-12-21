use chrono::{Duration, NaiveDate};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy)]
pub struct UserLearningSettings {
    pub avg_time_sec: f64,
    pub time_factor: f64,
    pub iterations: u8,
    pub pass_threshold: f64,
}

#[derive(Debug, Clone, Copy)]
struct ModelConstants {
    max_meanings: usize,
    lesson_capacity: usize,
    merge_remainder_below: usize,
    min_iterations: u8,
    max_iterations: u8,
    target_reflection: f64,
    reflection_deadband: f64,
    lesson_reflection_weight: f64,
    exam_reflection_weight: f64,
    min_weight: f64,
    max_weight: f64,
    weight_alpha: f64,
    weight_sensitivity: f64,
}

static CONSTANTS: OnceLock<ModelConstants> = OnceLock::new();
fn constants() -> &'static ModelConstants {
    CONSTANTS.get_or_init(|| ModelConstants {
        max_meanings: 300,
        lesson_capacity: 20,
        merge_remainder_below: 5,
        min_iterations: 3,
        max_iterations: 12,
        target_reflection: 0.8,
        reflection_deadband: 0.1,
        lesson_reflection_weight: 0.4,
        exam_reflection_weight: 0.6,
        min_weight: 0.6,
        max_weight: 1.8,
        weight_alpha: 0.1,
        weight_sensitivity: 0.4,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModelError {
    InvalidSettings(&'static str),
    MeaningCount(usize),
    InvalidElapsedTime,
    InvalidWeight,
    InvalidQuality,
    IncompleteExam { expected: usize, actual: usize },
    InvalidDate,
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSettings(m) => write!(f, "Invalid learning settings: {m}"),
            Self::MeaningCount(n) => write!(f, "Meaning count must be between 1 and 300; got {n}"),
            Self::InvalidElapsedTime => write!(f, "Elapsed time cannot be negative or non-finite"),
            Self::InvalidWeight => write!(f, "Weight must be between 0.6 and 1.8"),
            Self::InvalidQuality => write!(f, "Quality must be between 0 and 5"),
            Self::IncompleteExam { expected, actual } => {
                write!(f, "Exam requires {expected} answers; got {actual}")
            }
            Self::InvalidDate => write!(f, "Unable to calculate due date"),
        }
    }
}
impl std::error::Error for ModelError {}

#[derive(Debug, Clone, Copy)]
pub struct LearningModel {
    settings: UserLearningSettings,
}

// A plan validates the input, expands it into tasks, then arranges those tasks.
trait PlanTemplate {
    type Output;

    fn meetings(&self, model: &LearningModel) -> u8;
    fn arrange(&self, model: &LearningModel, tasks: Vec<u64>) -> Self::Output;

    fn generate(
        &self,
        model: &LearningModel,
        meanings: &[u64],
    ) -> Result<Self::Output, ModelError> {
        model.validate_meaning_count(meanings.len())?;
        let tasks = (0..self.meetings(model))
            .flat_map(|_| meanings.iter().copied())
            .collect();
        Ok(self.arrange(model, tasks))
    }
}

struct LessonPlan;

impl PlanTemplate for LessonPlan {
    type Output = Vec<Vec<u64>>;

    fn meetings(&self, model: &LearningModel) -> u8 {
        model.settings.iterations
    }

    fn arrange(&self, model: &LearningModel, tasks: Vec<u64>) -> Self::Output {
        let sizes = model.lesson_sizes(tasks.len());
        let mut tasks = tasks.into_iter();
        sizes
            .into_iter()
            .map(|size| tasks.by_ref().take(size).collect())
            .collect()
    }
}

struct ExamPlan;

impl PlanTemplate for ExamPlan {
    type Output = Vec<u64>;

    fn meetings(&self, _model: &LearningModel) -> u8 {
        1
    }

    fn arrange(&self, _model: &LearningModel, tasks: Vec<u64>) -> Self::Output {
        tasks
    }
}

impl LearningModel {
    pub fn from_settings(settings: UserLearningSettings) -> Result<Self, ModelError> {
        let c = constants();
        if !settings.avg_time_sec.is_finite() || settings.avg_time_sec <= 0.0 {
            return Err(ModelError::InvalidSettings("avg_time_sec must be positive"));
        }
        if !settings.time_factor.is_finite() || settings.time_factor <= 0.0 {
            return Err(ModelError::InvalidSettings("time_factor must be positive"));
        }
        if !(c.min_iterations..=c.max_iterations).contains(&settings.iterations) {
            return Err(ModelError::InvalidSettings("iterations are out of range"));
        }
        if !settings.pass_threshold.is_finite() || !(0.0..=1.0).contains(&settings.pass_threshold) {
            return Err(ModelError::InvalidSettings(
                "pass_threshold must be between 0 and 1",
            ));
        }
        Ok(Self { settings })
    }

    pub fn settings(&self) -> UserLearningSettings {
        self.settings
    }
    pub fn max_meanings(&self) -> usize {
        constants().max_meanings
    }
    pub fn max_answer_seconds(&self) -> f64 {
        self.settings.avg_time_sec * self.settings.time_factor
    }

    pub fn forecast_seconds(&self, meaning_count: usize) -> Result<u64, ModelError> {
        self.validate_meaning_count(meaning_count)?;
        let seconds = (self.settings.iterations as f64 + 1.0)
            * self.settings.avg_time_sec
            * meaning_count as f64;
        Ok(seconds.ceil() as u64)
    }

    pub fn lesson_sizes(&self, task_count: usize) -> Vec<usize> {
        if task_count == 0 {
            return vec![];
        }
        let c = constants();
        let mut sizes: Vec<usize> = (0..task_count)
            .step_by(c.lesson_capacity)
            .map(|start| (task_count - start).min(c.lesson_capacity))
            .collect();
        if sizes.len() > 1
            && sizes
                .last()
                .is_some_and(|last| *last < c.merge_remainder_below)
        {
            let tail = sizes.pop().expect("there is at least one lesson");
            *sizes.last_mut().expect("a prior lesson exists") += tail;
        }
        sizes
    }

    pub fn lesson_plan(&self, meanings: &[u64]) -> Result<Vec<Vec<u64>>, ModelError> {
        LessonPlan.generate(self, meanings)
    }

    pub fn exam_plan(&self, meanings: &[u64]) -> Result<Vec<u64>, ModelError> {
        ExamPlan.generate(self, meanings)
    }

    pub fn answer_quality(
        &self,
        correct: bool,
        elapsed_sec: f64,
        weight: f64,
    ) -> Result<f64, ModelError> {
        if !elapsed_sec.is_finite() || elapsed_sec < 0.0 {
            return Err(ModelError::InvalidElapsedTime);
        }
        if !weight.is_finite()
            || !(constants().min_weight..=constants().max_weight).contains(&weight)
        {
            return Err(ModelError::InvalidWeight);
        }
        let max_time = self.max_answer_seconds();
        if !correct || elapsed_sec >= max_time {
            return Ok(0.0);
        }
        Ok((weight * (5.0 - 4.0 * elapsed_sec / max_time)).clamp(0.0, 5.0))
    }

    pub fn exam_result(
        &self,
        qualities: &[f64],
        meaning_count: usize,
    ) -> Result<ExamResult, ModelError> {
        self.validate_meaning_count(meaning_count)?;
        if qualities.len() != meaning_count {
            return Err(ModelError::IncompleteExam {
                expected: meaning_count,
                actual: qualities.len(),
            });
        }
        validate_qualities(qualities)?;
        let score = qualities.iter().sum::<f64>() / (5.0 * meaning_count as f64);
        Ok(ExamResult {
            score,
            passed: score >= self.settings.pass_threshold,
        })
    }

    pub fn reflect_module(
        &self,
        lesson_qualities: &[f64],
        exam_qualities: &[f64],
        exam_passed: bool,
    ) -> Result<ModuleReflection, ModelError> {
        validate_qualities(lesson_qualities)?;
        validate_qualities(exam_qualities)?;
        if exam_qualities.is_empty() {
            return Err(ModelError::IncompleteExam {
                expected: 1,
                actual: 0,
            });
        }
        let lesson_mean = if lesson_qualities.is_empty() {
            0.0
        } else {
            lesson_qualities.iter().sum::<f64>() / (5.0 * lesson_qualities.len() as f64)
        };
        let exam_score = exam_qualities.iter().sum::<f64>() / (5.0 * exam_qualities.len() as f64);
        let c = constants();
        let used_exam_score = if exam_passed { exam_score } else { 0.0 };
        let rho =
            c.lesson_reflection_weight * lesson_mean + c.exam_reflection_weight * used_exam_score;
        let delta = if rho < c.target_reflection - c.reflection_deadband {
            1i8
        } else if rho > c.target_reflection + c.reflection_deadband {
            -1i8
        } else {
            0
        };
        let iterations = (self.settings.iterations as i16 + delta as i16)
            .clamp(c.min_iterations as i16, c.max_iterations as i16) as u8;
        Ok(ModuleReflection {
            lesson_mean,
            exam_score,
            rho,
            next_iterations: iterations,
        })
    }

    pub fn initial_review(&self, today: NaiveDate) -> Result<ReviewSchedule, ModelError> {
        Ok(ReviewSchedule {
            ease_factor: 2.5,
            cycle_count: 3,
            interval_days: 21,
            due_date: today
                .checked_add_signed(Duration::days(21))
                .ok_or(ModelError::InvalidDate)?,
            mature: false,
        })
    }

    pub fn review(
        &self,
        current: ReviewSchedule,
        quality: f64,
        today: NaiveDate,
    ) -> Result<ReviewSchedule, ModelError> {
        if !quality.is_finite() || !(0.0..=5.0).contains(&quality) {
            return Err(ModelError::InvalidQuality);
        }
        if quality < 3.0 {
            return Ok(ReviewSchedule {
                interval_days: 1,
                cycle_count: 0,
                due_date: today
                    .checked_add_signed(Duration::days(1))
                    .ok_or(ModelError::InvalidDate)?,
                mature: false,
                ..current
            });
        }
        let miss = 5.0 - quality;
        let ease_factor = (current.ease_factor + (0.1 - miss * (0.08 + miss * 0.02))).max(1.3);
        let base_interval = if current.cycle_count <= 3 {
            21
        } else {
            current.interval_days
        };
        let interval_days = ((base_interval as f64 * ease_factor).round() as u32).max(1);
        Ok(ReviewSchedule {
            ease_factor,
            cycle_count: current.cycle_count.saturating_add(1),
            interval_days,
            due_date: today
                .checked_add_signed(Duration::days(interval_days as i64))
                .ok_or(ModelError::InvalidDate)?,
            mature: interval_days >= 90,
        })
    }

    pub fn next_weight(
        &self,
        base_weight: f64,
        current_weight: f64,
        qualities: &[f64],
    ) -> Result<f64, ModelError> {
        if !base_weight.is_finite()
            || !current_weight.is_finite()
            || !(constants().min_weight..=constants().max_weight).contains(&base_weight)
            || !(constants().min_weight..=constants().max_weight).contains(&current_weight)
        {
            return Err(ModelError::InvalidWeight);
        }
        validate_qualities(qualities)?;
        if qualities.is_empty() {
            return Ok(current_weight.clamp(constants().min_weight, constants().max_weight));
        }
        let average = qualities.iter().sum::<f64>() / (5.0 * qualities.len() as f64);
        let c = constants();
        let target = base_weight * (1.0 - c.weight_sensitivity * (average - 0.5));
        Ok(
            ((1.0 - c.weight_alpha) * current_weight + c.weight_alpha * target)
                .clamp(c.min_weight, c.max_weight),
        )
    }

    fn validate_meaning_count(&self, count: usize) -> Result<(), ModelError> {
        if count == 0 || count > self.max_meanings() {
            return Err(ModelError::MeaningCount(count));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExamResult {
    pub score: f64,
    pub passed: bool,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModuleReflection {
    pub lesson_mean: f64,
    pub exam_score: f64,
    pub rho: f64,
    pub next_iterations: u8,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviewSchedule {
    pub ease_factor: f64,
    pub cycle_count: u32,
    pub interval_days: u32,
    pub due_date: NaiveDate,
    pub mature: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyState {
    New,
    Learning,
    Ready,
    Free,
    Mature,
}
impl StudyState {
    pub fn after_lesson(self, last_meeting: bool) -> Self {
        match self {
            Self::New if last_meeting => Self::Ready,
            Self::New => Self::Learning,
            Self::Learning if last_meeting => Self::Ready,
            other => other,
        }
    }
    pub fn after_exam(self, passed: bool) -> Self {
        match (self, passed) {
            (Self::Ready, true) => Self::Free,
            (Self::Ready, false) => Self::Learning,
            (state, _) => state,
        }
    }
}

fn validate_qualities(qualities: &[f64]) -> Result<(), ModelError> {
    if qualities
        .iter()
        .any(|q| !q.is_finite() || !(0.0..=5.0).contains(q))
    {
        return Err(ModelError::InvalidQuality);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn model() -> LearningModel {
        LearningModel::from_settings(UserLearningSettings {
            avg_time_sec: 20.0,
            time_factor: 9.0,
            iterations: 6,
            pass_threshold: 0.8,
        })
        .unwrap()
    }

    #[test]
    fn forecast_matches_control_calculation() {
        assert_eq!(model().forecast_seconds(5).unwrap(), 700);
    }
    #[test]
    fn lesson_remainder_rules_match_strategy() {
        let m = model();
        assert_eq!(m.lesson_sizes(0), Vec::<usize>::new());
        assert_eq!(m.lesson_sizes(1), vec![1]);
        assert_eq!(m.lesson_sizes(24), vec![24]);
        assert_eq!(m.lesson_sizes(25), vec![20, 5]);
        assert_eq!(m.lesson_sizes(30), vec![20, 10]);
    }
    #[test]
    fn answer_quality_matches_threshold_examples() {
        let m = model();
        assert_eq!(m.answer_quality(false, 1.0, 1.0).unwrap(), 0.0);
        assert!((m.answer_quality(true, 45.0, 1.0).unwrap() - 4.0).abs() < 1e-9);
        assert_eq!(m.answer_quality(true, 180.0, 1.0).unwrap(), 0.0);
    }
    #[test]
    fn exam_uses_unrounded_threshold() {
        let m = model();
        assert!(m.exam_result(&[4.0; 5], 5).unwrap().passed);
        assert!(!m.exam_result(&[3.8, 3.8, 3.8, 3.8, 3.8], 5).unwrap().passed);
    }
    #[test]
    fn review_resets_on_low_quality_and_advances_on_success() {
        let m = model();
        let today = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let initial = m.initial_review(today).unwrap();
        assert_eq!(initial.interval_days, 21);
        assert_eq!(
            initial.due_date,
            NaiveDate::from_ymd_opt(2026, 1, 22).unwrap()
        );
        let missed = m.review(initial, 2.9, today).unwrap();
        assert_eq!(missed.interval_days, 1);
        assert_eq!(missed.cycle_count, 0);
        assert_eq!(
            missed.due_date,
            NaiveDate::from_ymd_opt(2026, 1, 2).unwrap()
        );
        assert!(!missed.mature);

        let first_success = m.review(initial, 5.0, initial.due_date).unwrap();
        assert_eq!(first_success.interval_days, 55);
        assert!(!first_success.mature);
        let mature = m
            .review(first_success, 5.0, first_success.due_date)
            .unwrap();
        assert!(mature.interval_days >= 90);
        assert!(mature.mature);
    }
    #[test]
    fn weight_stays_in_model_bounds() {
        let m = model();
        let next = m.next_weight(1.0, 1.0, &[0.0; 10]).unwrap();
        assert!(next > 1.0 && next <= 1.8);
    }
}
