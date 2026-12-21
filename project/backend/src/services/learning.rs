use crate::{
    models::learning::{
        ExerciseType, LearnerLesson, LearnerModule, LearningHistory, LessonAnswer, LessonPreview,
        LessonResult, NewModule, VerificationStrategy,
    },
    repositories::learning,
    services::{
        error::ServiceError,
        math_model::{LearningModel, UserLearningSettings},
    },
    state::AppState,
};

#[derive(Debug)]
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

#[derive(Debug)]
pub struct StartedModule {
    pub module_id: u64,
    pub preview: ModulePreview,
}

fn build_model(
    avg_time_sec: f64,
    time_factor: f64,
    iterations: usize,
    pass_threshold: f64,
) -> Result<LearningModel, ServiceError> {
    let iterations = u8::try_from(iterations).map_err(|_| {
        ServiceError::Validation("Число встреч выходит за допустимые границы".into())
    })?;
    LearningModel::from_settings(UserLearningSettings {
        avg_time_sec,
        time_factor,
        iterations,
        pass_threshold,
    })
    .map_err(|e| ServiceError::Validation(e.to_string()))
}

fn preview(
    deck_id: u64,
    title: String,
    meanings: &[u64],
    model: LearningModel,
) -> Result<(ModulePreview, Vec<Vec<u64>>), ServiceError> {
    let lesson_plan = model
        .lesson_plan(meanings)
        .map_err(|e| ServiceError::Validation(e.to_string()))?;
    let exam_plan = model
        .exam_plan(meanings)
        .map_err(|e| ServiceError::Validation(e.to_string()))?;
    let settings = model.settings();
    let estimated_seconds = model
        .forecast_seconds(meanings.len())
        .map_err(|e| ServiceError::Validation(e.to_string()))?;
    let result = ModulePreview {
        deck_id,
        deck_title: title,
        meaning_count: meanings.len(),
        iterations: settings.iterations as usize,
        avg_time_sec: settings.avg_time_sec,
        max_answer_seconds: model.max_answer_seconds(),
        pass_threshold: settings.pass_threshold,
        estimated_seconds,
        lesson_sizes: lesson_plan.iter().map(Vec::len).collect(),
        exam_size: exam_plan.len(),
    };
    Ok((result, lesson_plan))
}

pub async fn module_preview(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
) -> Result<ModulePreview, ServiceError> {
    let mut tx = state.db.begin().await?;
    let (title, meanings, used) = learning::meanings_for_owned_deck(&mut tx, user_id, deck_id)
        .await
        .map_err(map_db)?;
    ensure_deck_unused(used)?;
    validate_meanings(meanings.len())?;
    let (avg, factor, iterations, threshold) = learning::settings(&mut tx, user_id).await?;
    tx.commit().await?;
    let model = build_model(avg, factor, iterations, threshold)?;
    Ok(preview(deck_id, title, &meanings, model)?.0)
}

pub async fn start_module(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
) -> Result<StartedModule, ServiceError> {
    let mut tx = state.db.begin().await?;
    let (title, meanings, used) = learning::meanings_for_owned_deck(&mut tx, user_id, deck_id)
        .await
        .map_err(map_db)?;
    ensure_deck_unused(used)?;
    validate_meanings(meanings.len())?;
    let (avg, factor, iterations, threshold) = learning::settings(&mut tx, user_id).await?;
    let model = build_model(avg, factor, iterations, threshold)?;
    let (preview, lesson_plan) = preview(deck_id, title.clone(), &meanings, model)?;
    let lesson_sizes: Vec<usize> = lesson_plan.iter().map(Vec::len).collect();
    let task_blocks: Vec<u64> = lesson_plan.into_iter().flatten().collect();
    let module_id = learning::create_module(
        &mut tx,
        NewModule {
            user_id,
            title: &title,
            deck_id,
            avg_time_sec: avg,
            time_factor: factor,
            iterations,
            task_blocks: &task_blocks,
            meanings: &meanings,
            lesson_sizes: &lesson_sizes,
        },
    )
    .await
    .map_err(map_db)?;
    tx.commit().await?;
    Ok(StartedModule { module_id, preview })
}

pub async fn learner_module(
    state: &AppState,
    user_id: u64,
    module_id: u64,
) -> Result<LearnerModule, ServiceError> {
    learning::learner_module(&state.db, user_id, module_id)
        .await
        .map_err(map_db)
}

pub async fn learner_modules(
    state: &AppState,
    user_id: u64,
) -> Result<Vec<LearnerModule>, ServiceError> {
    learning::learner_modules(&state.db, user_id)
        .await
        .map_err(map_db)
}

pub async fn learner_lesson(
    state: &AppState,
    user_id: u64,
    lesson_id: u64,
) -> Result<LearnerLesson, ServiceError> {
    learning::learner_lesson(&state.db, user_id, lesson_id)
        .await
        .map_err(map_db)
}

pub async fn lesson_preview(
    state: &AppState,
    user_id: u64,
    lesson_id: u64,
) -> Result<LessonPreview, ServiceError> {
    learning::lesson_preview(&state.db, user_id, lesson_id)
        .await
        .map_err(map_db)
}

pub async fn module_history(
    state: &AppState,
    user_id: u64,
    module_id: u64,
) -> Result<LearningHistory, ServiceError> {
    learning::module_history(&state.db, user_id, module_id)
        .await
        .map_err(map_db)
}

pub async fn exam_state(
    state: &AppState,
    user_id: u64,
    module_id: u64,
) -> Result<crate::models::learning::ExamState, ServiceError> {
    crate::repositories::exams::state(&state.db, user_id, module_id)
        .await
        .map_err(map_db)
}

pub async fn start_exam(
    state: &AppState,
    user_id: u64,
    module_id: u64,
) -> Result<crate::models::learning::ExamAttempt, ServiceError> {
    crate::repositories::exams::start(&state.db, user_id, module_id)
        .await
        .map_err(map_exam_db)
}

pub async fn answer_exam(
    state: &AppState,
    user_id: u64,
    module_id: u64,
    position: u32,
    response_text: String,
    elapsed_sec: f64,
) -> Result<crate::models::learning::ExamAnswerOutcome, ServiceError> {
    if response_text.trim().is_empty() || response_text.chars().count() > 2_000 {
        return Err(ServiceError::Validation(
            "Введите ответ длиной от 1 до 2000 символов".into(),
        ));
    }
    if !elapsed_sec.is_finite() || elapsed_sec < 0.0 || elapsed_sec > 86_400.0 {
        return Err(ServiceError::Validation(
            "Время ответа должно быть от 0 до 24 часов".into(),
        ));
    }
    let outcome = crate::repositories::exams::answer(
        &state.db,
        user_id,
        module_id,
        position,
        response_text.trim(),
        elapsed_sec,
    )
    .await
    .map_err(map_exam_db)?;
    if outcome.newly_finished && outcome.result.as_ref().is_some_and(|result| !result.passed) {
        if let Err(error) = crate::repositories::streaks::recalculate_user(&state.db, user_id).await
        {
            tracing::error!(user_id, %error, "Failed to update daily streak after failed exam");
        }
    }
    Ok(outcome)
}

fn map_exam_db(error: sqlx::Error) -> ServiceError {
    match error {
        sqlx::Error::Protocol(message) if message.contains("already") => {
            ServiceError::Conflict("Экзамен уже завершён или ответ сохранён")
        }
        sqlx::Error::Protocol(message) if message.contains("must") || message.contains("order") => {
            ServiceError::Conflict("Проверьте готовность модуля и порядок ответа")
        }
        other => map_db(other),
    }
}

#[derive(Debug, Clone)]
pub struct AnswerEvaluation {
    pub correct_answer: String,
    pub is_correct: bool,
    pub elapsed_sec: f64,
    pub quality: f64,
    pub weight_used: f64,
    pub progress_state: String,
}

pub async fn submit_lesson_answer(
    state: &AppState,
    user_id: u64,
    lesson_id: u64,
    position: u32,
    mut response_text: String,
    choice_id: Option<u64>,
    elapsed_sec: f64,
) -> Result<AnswerEvaluation, ServiceError> {
    if !elapsed_sec.is_finite() || elapsed_sec < 0.0 || elapsed_sec > 86_400.0 {
        return Err(ServiceError::Validation(
            "Время ответа должно быть от 0 до 24 часов".into(),
        ));
    }
    if choice_id.is_none()
        && (response_text.trim().is_empty() || response_text.chars().count() > 2_000)
    {
        return Err(ServiceError::Validation(
            "Введите ответ длиной от 1 до 2000 символов".into(),
        ));
    }
    let context = match learning::answer_context(&state.db, user_id, lesson_id, position).await {
        Ok(context) => context,
        Err(error) => {
            tracing::error!(%error, user_id, lesson_id, position, stage = "load_answer_context", "lesson answer failed");
            return Err(map_db(error));
        }
    };
    let correct_answer = context
        .exercise_type
        .correct_answer(&context.term, &context.translation)
        .to_owned();
    if matches!(context.verification, VerificationStrategy::ChoiceId) {
        if !context
            .choices
            .iter()
            .any(|choice| Some(choice.id) == choice_id)
        {
            return Err(ServiceError::Validation(
                "Выберите один из предложенных вариантов".into(),
            ));
        }
        response_text = context
            .choices
            .iter()
            .find(|choice| Some(choice.id) == choice_id)
            .expect("choice was validated above")
            .text
            .clone();
    } else if choice_id.is_some() {
        return Err(ServiceError::Validation(
            "Для этого задания введите ответ текстом".into(),
        ));
    }
    let weight = match context.exercise_type {
        ExerciseType::ChooseTerm | ExerciseType::ChooseTranslation => 0.75,
        ExerciseType::ListenTerm | ExerciseType::ListenTranslation => 1.25,
        _ => 1.0,
    };
    let is_correct = match context.verification {
        VerificationStrategy::ChoiceId => choice_id == Some(context.correct_choice_id),
        VerificationStrategy::NormalizedText => {
            answers_match(&response_text, &correct_answer, true)
        }
    };
    let model = LearningModel::from_settings(UserLearningSettings {
        avg_time_sec: context.avg_time_sec,
        time_factor: context.time_factor,
        iterations: context.iterations,
        pass_threshold: 0.8,
    })
    .map_err(|error| ServiceError::Validation(error.to_string()))?;
    let quality = model
        .answer_quality(is_correct, elapsed_sec, weight)
        .map_err(|error| ServiceError::Validation(error.to_string()))?;
    let progress_state = learning::record_lesson_answer(
        &state.db,
        LessonAnswer {
            user_id,
            lesson_id,
            position,
            block_id: context.block_id,
            response_text: &response_text,
            elapsed_sec,
            is_correct,
            quality,
            weight_used: weight,
            legacy_exercises: context.legacy_exercises,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, user_id, lesson_id, position, stage = "record_answer", "lesson answer failed");
        map_db(error)
    })?;
    let Some(progress_state) = progress_state else {
        return Err(ServiceError::Conflict(
            "Ответ уже сохранён. Обновите урок, чтобы продолжить.",
        ));
    };
    Ok(AnswerEvaluation {
        correct_answer,
        is_correct,
        elapsed_sec,
        quality,
        weight_used: weight,
        progress_state,
    })
}

fn normalize_answer(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|character| character.is_alphanumeric())
        .collect()
}

pub(crate) fn answers_match(response: &str, correct: &str, allow_small_typo: bool) -> bool {
    if !allow_small_typo {
        return response == correct;
    }
    let response = normalize_answer(response);
    let correct = normalize_answer(correct);
    if correct.is_empty() || response.is_empty() {
        return false;
    }
    if response == correct {
        return true;
    }
    let left: Vec<char> = response.chars().collect();
    let right: Vec<char> = correct.chars().collect();
    let longest = left.len().max(right.len());
    let limit = if longest >= 12 {
        2
    } else if longest >= 4 {
        1
    } else {
        0
    };
    if limit == 0 || left.len().abs_diff(right.len()) > limit {
        return false;
    }
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    for (left_index, left_character) in left.iter().enumerate() {
        let mut current = vec![left_index + 1; right.len() + 1];
        for (right_index, right_character) in right.iter().enumerate() {
            current[right_index + 1] = (previous[right_index + 1] + 1)
                .min(current[right_index] + 1)
                .min(previous[right_index] + usize::from(left_character != right_character));
        }
        if current.iter().min().copied().unwrap_or(limit + 1) > limit {
            return false;
        }
        previous = current;
    }
    previous[right.len()] <= limit
}

#[cfg(test)]
mod answer_tests {
    use super::answers_match;

    #[test]
    fn text_strategy_normalizes_case_and_punctuation_with_small_typo_support() {
        assert!(answers_match("Mela!", "mela", true));
        assert!(answers_match("mel", "mela", true));
        assert!(!answers_match("pera", "mela", true));
        assert!(!answers_match("mela", "pera", false));
    }
}

pub async fn complete_lesson(
    state: &AppState,
    user_id: u64,
    lesson_id: u64,
) -> Result<LessonResult, ServiceError> {
    let result = learning::complete_lesson(&state.db, user_id, lesson_id)
        .await
        .map_err(map_db)?
        .ok_or(ServiceError::Conflict(
            "Ответьте на все задания урока по порядку",
        ))?;
    if let Err(error) = crate::repositories::streaks::recalculate_user(&state.db, user_id).await {
        tracing::error!(user_id, %error, "Failed to update daily streak after lesson completion");
    }
    Ok(result)
}

fn validate_meanings(count: usize) -> Result<(), ServiceError> {
    if count == 0 {
        return Err(ServiceError::Validation(
            "В словаре нет карточек со смыслом для обучения".into(),
        ));
    }
    if count > 300 {
        return Err(ServiceError::Validation(
            "Для одного модуля можно выбрать не больше 300 смыслов".into(),
        ));
    }
    Ok(())
}

fn ensure_deck_unused(used: bool) -> Result<(), ServiceError> {
    if used {
        return Err(ServiceError::Conflict(
            "Этот словарь уже используется в учебном модуле",
        ));
    }
    Ok(())
}

fn map_db(error: sqlx::Error) -> ServiceError {
    match error {
        sqlx::Error::RowNotFound => ServiceError::NotFound,
        other => other.into(),
    }
}
