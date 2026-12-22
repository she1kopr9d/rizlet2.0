use crate::{
    models::learning::{ReviewAnswerOutcome, ReviewQueueItem},
    repositories::review,
    services::error::ServiceError,
    state::AppState,
    utils::{
        exercises::answers_match,
        math_model::{LearningModel, UserLearningSettings},
        review_adapter::ReviewProgressAdapter,
    },
};
use chrono::Utc;
use rust_decimal::prelude::ToPrimitive;

pub async fn due_queue(
    state: &AppState,
    user_id: u64,
    page: crate::common::pagination::Pagination,
) -> Result<crate::common::pagination::Page<ReviewQueueItem>, ServiceError> {
    review::due_queue(&state.db, user_id, page)
        .await
        .map_err(ServiceError::from)
}

pub async fn answer(
    state: &AppState,
    user_id: u64,
    block_id: u64,
    response_text: String,
    elapsed_sec: f64,
) -> Result<ReviewAnswerOutcome, ServiceError> {
    let response_text = response_text.trim().to_owned();
    if response_text.is_empty() || response_text.chars().count() > 2_000 {
        return Err(ServiceError::Validation(
            "Введите ответ длиной от 1 до 2000 символов".into(),
        ));
    }
    if !elapsed_sec.is_finite() || elapsed_sec < 0.0 || elapsed_sec > 86_400.0 {
        return Err(ServiceError::Validation(
            "Время ответа должно быть от 0 до 24 часов".into(),
        ));
    }

    let mut tx = state.db.begin().await?;
    let item = review::lock_review(&mut tx, user_id, block_id)
        .await?
        .ok_or(ServiceError::Conflict(
            "Смысл уже повторён или пока не доступен",
        ))?;
    let avg_time_sec = item
        .avg_time_sec
        .to_f64()
        .ok_or_else(|| ServiceError::Internal("Некорректное среднее время ответа".into()))?;
    let time_factor = item
        .time_factor
        .to_f64()
        .ok_or_else(|| ServiceError::Internal("Некорректный временной коэффициент".into()))?;
    let pass_threshold = item
        .pass_threshold
        .to_f64()
        .ok_or_else(|| ServiceError::Internal("Некорректный порог оценки".into()))?;
    let current_weight = item
        .current_weight
        .to_f64()
        .ok_or_else(|| ServiceError::Internal("Некорректный вес смысла".into()))?;
    let model = LearningModel::from_settings(UserLearningSettings {
        avg_time_sec,
        time_factor,
        iterations: item.iterations,
        pass_threshold,
    })
    .map_err(|error| ServiceError::Internal(error.to_string()))?;

    let is_correct = answers_match(&response_text, &item.correct_answer, true);
    let quality = model
        .answer_quality(is_correct, elapsed_sec, current_weight)
        .map_err(|error| ServiceError::Validation(error.to_string()))?;
    let old_schedule = ReviewProgressAdapter::from_storage(&item)?;
    let next_schedule = model
        .review(old_schedule, quality, Utc::now().date_naive())
        .map_err(|error| ServiceError::Internal(error.to_string()))?;
    let update = ReviewProgressAdapter::to_storage(next_schedule)?;
    if !review::save_schedule(
        &mut tx,
        user_id,
        block_id,
        update.state,
        update.ease_factor,
        update.cycle_count,
        update.interval_days,
        update.due_date,
    )
    .await?
    {
        return Err(ServiceError::Conflict(
            "Смысл уже повторён или пока не доступен",
        ));
    }
    tx.commit().await?;
    Ok(ReviewAnswerOutcome {
        block_id,
        prompt: item.prompt,
        response_text,
        correct_answer: item.correct_answer,
        is_correct,
        quality,
        old_interval_days: old_schedule.interval_days,
        new_interval_days: update.interval_days,
        due_date: update.due_date,
        state: update.state.into(),
    })
}
