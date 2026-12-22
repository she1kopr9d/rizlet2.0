use crate::utils::streaks::{Activity, ActivityEvent, calculate};
use chrono::Utc;
use sqlx::{MySqlConnection, MySqlPool};

// lesson_completions хранит только первое прохождение. Для старых данных
// учитываем его, если в этот день нет завершённой сессии того же урока.
pub async fn activity(db: &mut MySqlConnection, user_id: u64) -> sqlx::Result<Activity> {
    let events = sqlx::query_as::<_, ActivityEvent>(
        "SELECT finished_at AS happened_at, passed AS exam_passed, session_id
         FROM study_sessions
         WHERE user_id=? AND finished_at IS NOT NULL
           AND (lesson_id IS NOT NULL OR exam_module_id IS NOT NULL)
         UNION ALL
         SELECT c.completed_at, NULL, 0
         FROM lesson_completions c
         WHERE c.user_id=? AND NOT EXISTS (
             SELECT 1 FROM study_sessions s
             WHERE s.user_id=c.user_id AND s.lesson_id=c.lesson_id
               AND DATE(s.finished_at)=DATE(c.completed_at)
         )
         ORDER BY happened_at, session_id",
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_all(db)
    .await?;
    Ok(calculate(events, Utc::now().date_naive()))
}

pub async fn recalculate_all(pool: &MySqlPool) -> sqlx::Result<u64> {
    let user_ids: Vec<u64> = sqlx::query_scalar("SELECT user_id FROM users ORDER BY user_id")
        .fetch_all(pool)
        .await?;
    for user_id in &user_ids {
        recalculate_user(pool, *user_id).await?;
    }
    Ok(user_ids.len() as u64)
}

pub async fn recalculate_user(pool: &MySqlPool, user_id: u64) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT user_id FROM user_stats WHERE user_id=? FOR UPDATE")
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
    let state = activity(&mut tx, user_id).await?;
    sqlx::query(
        "UPDATE user_stats
         SET day_streak=?, max_day_streak=?, skips_left=?, last_activity_date=?
         WHERE user_id=?",
    )
    .bind(state.current)
    .bind(state.maximum)
    .bind(state.skips_left)
    .bind(state.last_lesson_date)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}
