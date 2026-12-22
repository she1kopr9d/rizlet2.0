use crate::{
    models::learning::{
        LearnerLesson, LearnerModule, LearningHistory, LessonAnswer, LessonPreview, LessonResult,
        NewModule,
    },
    repositories::learning,
    services::error::ServiceError,
    state::AppState,
    utils::math_model::{LearningModel, UserLearningSettings},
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
    page: crate::common::pagination::Pagination,
) -> Result<LearnerModule, ServiceError> {
    learning::learner_module(&state.db, user_id, module_id, page)
        .await
        .map_err(map_db)
}

pub async fn learner_modules(
    state: &AppState,
    user_id: u64,
    page: crate::common::pagination::Pagination,
) -> Result<crate::common::pagination::Page<crate::models::learning::ModuleProgress>, ServiceError>
{
    learning::learner_modules(&state.db, user_id, page)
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
    page: crate::common::pagination::Pagination,
) -> Result<LessonPreview, ServiceError> {
    learning::lesson_preview(&state.db, user_id, lesson_id, page)
        .await
        .map_err(map_db)
}

pub async fn module_history(
    state: &AppState,
    user_id: u64,
    module_id: u64,
    sessions_page: crate::common::pagination::Pagination,
    exam_attempts_page: crate::common::pagination::Pagination,
) -> Result<LearningHistory, ServiceError> {
    learning::module_history(
        &state.db,
        user_id,
        module_id,
        sessions_page,
        exam_attempts_page,
    )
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

fn validate_answer(
    response_text: &str,
    choice_id: Option<u64>,
    elapsed_sec: f64,
) -> Result<(), ServiceError> {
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
    Ok(())
}

pub async fn answer_exam(
    state: &AppState,
    user_id: u64,
    module_id: u64,
    position: u32,
    response_text: String,
    elapsed_sec: f64,
) -> Result<crate::models::learning::ExamAnswerOutcome, ServiceError> {
    validate_answer(&response_text, None, elapsed_sec)?;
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
    response_text: String,
    choice_id: Option<u64>,
    elapsed_sec: f64,
) -> Result<AnswerEvaluation, ServiceError> {
    validate_answer(&response_text, choice_id, elapsed_sec)?;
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
    let checked = context
        .verification
        .check(
            response_text,
            choice_id,
            &context.choices,
            context.correct_choice_id,
            &correct_answer,
        )
        .map_err(|message| ServiceError::Validation(message.into()))?;
    let response_text = checked.text;
    let is_correct = checked.is_correct;
    let weight = context.exercise_type.weight();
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
