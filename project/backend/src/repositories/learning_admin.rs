use crate::{
    common::pagination::Pagination,
    models::inputs::{SettingsInput, StatsInput},
    models::learning::{Answer, LearnerDetails, LearningSettings, ModuleDetails, UserStats},
};
use sqlx::MySqlPool;

pub async fn learner(
    db: &MySqlPool,
    id: u64,
    modules_page: crate::common::pagination::Pagination,
    sessions_page: crate::common::pagination::Pagination,
    progress_page: crate::common::pagination::Pagination,
) -> sqlx::Result<LearnerDetails> {
    let mut tx = db.begin().await?;
    let stats = sqlx::query_as("SELECT * FROM user_stats WHERE user_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let settings = sqlx::query_as("SELECT * FROM learning_settings WHERE user_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let modules_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM modules WHERE user_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let modules = sqlx::query_as(
        "SELECT * FROM modules WHERE user_id=? ORDER BY position,module_id LIMIT ? OFFSET ?",
    )
    .bind(id)
    .bind(modules_page.limit())
    .bind(modules_page.offset())
    .fetch_all(&mut *tx)
    .await?;
    let sessions_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM study_sessions WHERE user_id=?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    let sessions = sqlx::query_as(
        "SELECT * FROM study_sessions WHERE user_id=? ORDER BY session_id DESC LIMIT ? OFFSET ?",
    )
    .bind(id)
    .bind(sessions_page.limit())
    .bind(sessions_page.offset())
    .fetch_all(&mut *tx)
    .await?;
    let progress_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM block_progress WHERE user_id=?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    let progress = sqlx::query_as(
        "SELECT user_id,block_id,CONVERT(state USING utf8mb4) COLLATE utf8mb4_0900_as_ci AS state,
        current_weight,ease_factor,cycle_count,interval_days,due_date
        FROM block_progress WHERE user_id=? ORDER BY block_id LIMIT ? OFFSET ?",
    )
    .bind(id)
    .bind(progress_page.limit())
    .bind(progress_page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(LearnerDetails {
        progress_meta: progress_page.meta(progress_total as u64),
        sessions_meta: sessions_page.meta(sessions_total as u64),
        modules_meta: modules_page.meta(modules_total as u64),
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

pub async fn module(
    db: &MySqlPool,
    id: u64,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<ModuleDetails> {
    let mut tx = db.begin().await?;
    let module = sqlx::query_as("SELECT * FROM modules WHERE module_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let exam = sqlx::query_as("SELECT * FROM exams WHERE module_id=?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let decks = sqlx::query_as("SELECT * FROM module_decks WHERE module_id=? ORDER BY deck_id")
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM lessons WHERE module_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let lessons = sqlx::query_as(
        "SELECT * FROM lessons WHERE module_id=? ORDER BY position,lesson_id LIMIT ? OFFSET ?",
    )
    .bind(id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    let tasks = sqlx::query_as(
        "SELECT t.*
        FROM lesson_tasks t
        JOIN (SELECT lesson_id,position FROM lessons WHERE module_id=? ORDER BY position,lesson_id LIMIT ? OFFSET ?) l USING(lesson_id) ORDER BY l.position,t.position",
    )
    .bind(id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ModuleDetails {
        lessons_meta: page.meta(total as u64),
        module,
        exam,
        decks,
        lessons,
        tasks,
    })
}

pub async fn answers(
    db: &MySqlPool,
    id: u64,
    page: Pagination,
) -> sqlx::Result<crate::common::pagination::Page<Answer>> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT session_id FROM study_sessions WHERE session_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM answers WHERE session_id=?")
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
    Ok(page.finish(answers, total as u64))
}
