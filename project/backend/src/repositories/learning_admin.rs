use crate::{
    api::dto::administration::{SettingsInput, StatsInput},
    common::pagination::Pagination,
    models::learning::{Answer, LearnerDetails, LearningSettings, ModuleDetails, UserStats},
};
use sqlx::MySqlPool;

pub async fn learner(db: &MySqlPool, id: u64) -> sqlx::Result<LearnerDetails> {
    let mut tx = db.begin().await?;
    let stats = sqlx::query_as("SELECT * FROM user_stats WHERE user_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let settings = sqlx::query_as("SELECT * FROM learning_settings WHERE user_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let modules =
        sqlx::query_as("SELECT * FROM modules WHERE user_id=? ORDER BY position LIMIT 50")
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
    let sessions = sqlx::query_as(
        "SELECT * FROM study_sessions WHERE user_id=? ORDER BY session_id DESC LIMIT 50",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let progress = sqlx::query_as(
        "SELECT user_id,block_id,CONVERT(state USING utf8mb4) COLLATE utf8mb4_0900_as_ci AS state,
        current_weight,ease_factor,cycle_count,interval_days,due_date
        FROM block_progress WHERE user_id=? ORDER BY block_id LIMIT 50",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(LearnerDetails {
        stats,
        settings,
        modules,
        sessions,
        progress,
    })
}

pub async fn save_stats(db: &MySqlPool, id: u64, input: StatsInput) -> sqlx::Result<UserStats> {
    let mut tx = db.begin().await?;
    sqlx::query(
        "UPDATE user_stats
        SET exam_streak=?, max_exam_streak=?, day_streak=?, max_day_streak=?, skips_left=?, last_activity_date=?
        WHERE user_id=?",
    )
        .bind(input.exam_streak)
        .bind(input.max_exam_streak)
        .bind(input.day_streak)
        .bind(input.max_day_streak)
        .bind(input.skips_left)
        .bind(input.last_activity_date)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let stats = sqlx::query_as("SELECT * FROM user_stats WHERE user_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(stats)
}

pub async fn save_settings(
    db: &MySqlPool,
    id: u64,
    input: SettingsInput,
) -> sqlx::Result<LearningSettings> {
    let mut tx = db.begin().await?;
    sqlx::query(
        "UPDATE learning_settings
        SET avg_time_sec=?, time_factor=?, iterations=?, pass_threshold=?
        WHERE user_id=?",
    )
    .bind(input.avg_time_sec)
    .bind(input.time_factor)
    .bind(input.iterations)
    .bind(input.pass_threshold)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let settings = sqlx::query_as("SELECT * FROM learning_settings WHERE user_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(settings)
}

pub async fn module(db: &MySqlPool, id: u64) -> sqlx::Result<ModuleDetails> {
    let mut tx = db.begin().await?;
    let module = sqlx::query_as("SELECT * FROM modules WHERE module_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let exam = sqlx::query_as("SELECT * FROM exams WHERE module_id=?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let decks =
        sqlx::query_as("SELECT * FROM module_decks WHERE module_id=? ORDER BY deck_id LIMIT 100")
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
    let lessons =
        sqlx::query_as("SELECT * FROM lessons WHERE module_id=? ORDER BY position LIMIT 100")
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
    let tasks = sqlx::query_as(
        "SELECT t.*
        FROM lesson_tasks t
        JOIN lessons l USING(lesson_id)
        WHERE l.module_id=?
        ORDER BY l.position, t.position
        LIMIT 1500",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ModuleDetails {
        module,
        exam,
        decks,
        lessons,
        tasks,
    })
}

pub async fn answers(db: &MySqlPool, id: u64, page: Pagination) -> sqlx::Result<Vec<Answer>> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT session_id FROM study_sessions WHERE session_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let answers = sqlx::query_as(
        "SELECT * FROM answers WHERE session_id=? ORDER BY sequence_no LIMIT ? OFFSET ?",
    )
    .bind(id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(answers)
}
