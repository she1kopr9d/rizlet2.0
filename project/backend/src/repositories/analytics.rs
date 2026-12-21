use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

use crate::common::pagination::{Page, Pagination};

#[derive(Debug, Serialize)]
pub struct Overview {
    pub period_days: u32,
    pub users_total: i64,
    pub users_active: i64,
    pub users_new: i64,
    pub answers_total: i64,
    pub sessions_total: i64,
    pub accuracy_percent: f64,
    pub average_answer_seconds: f64,
    pub correct_answer_seconds: f64,
    pub incorrect_answer_seconds: f64,
    pub decks_total: i64,
    pub cards_total: i64,
    pub daily: Vec<DailyOverview>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DailyOverview {
    pub date: NaiveDate,
    pub answers: i64,
    pub correct: i64,
    pub average_answer_seconds: Option<f64>,
    pub correct_answer_seconds: Option<f64>,
    pub incorrect_answer_seconds: Option<f64>,
    pub active_users: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserSummary {
    pub id: u64,
    pub username: String,
    pub display_name: String,
    pub created_at: DateTime<Utc>,
    pub answers: i64,
    pub correct: i64,
    pub sessions: i64,
    pub average_answer_seconds: Option<f64>,
    pub correct_answer_seconds: Option<f64>,
    pub incorrect_answer_seconds: Option<f64>,
    pub last_activity_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserDaily {
    pub date: NaiveDate,
    pub answers: i64,
    pub correct: i64,
    pub average_answer_seconds: Option<f64>,
    pub correct_answer_seconds: Option<f64>,
    pub incorrect_answer_seconds: Option<f64>,
    pub sessions: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DifficultCard {
    pub card_id: u64,
    pub label: String,
    pub attempts: i64,
    pub errors: i64,
    pub average_answer_seconds: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct UserDetail {
    pub user: UserSummary,
    pub period_days: u32,
    pub daily: Vec<UserDaily>,
    pub difficult_cards: Vec<DifficultCard>,
}

fn since(days: u32) -> DateTime<Utc> {
    Utc::now() - Duration::days(i64::from(days))
}

pub async fn overview(pool: &MySqlPool, days: u32) -> sqlx::Result<Overview> {
    let start = since(days);
    let (
        users_total,
        users_active,
        users_new,
        answers_total,
        correct,
        sessions_total,
        avg,
        correct_avg,
        incorrect_avg,
    ): (
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
        Option<f64>,
        Option<f64>,
        Option<f64>,
    ) = sqlx::query_as(
        "SELECT
            (SELECT COUNT(*) FROM users),
            (SELECT COUNT(DISTINCT ss.user_id) FROM study_sessions ss
                JOIN answers a ON a.session_id=ss.session_id WHERE a.answered_at >= ?),
            (SELECT COUNT(*) FROM users WHERE created_at >= ?),
            COUNT(a.session_id),
            CAST(COALESCE(SUM(a.is_correct), 0) AS SIGNED),
            COUNT(DISTINCT ss.session_id),
            AVG(CAST(a.elapsed_sec AS DOUBLE)),
            AVG(CASE WHEN a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END),
            AVG(CASE WHEN NOT a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END)
         FROM study_sessions ss
         JOIN answers a ON a.session_id=ss.session_id
         WHERE a.answered_at >= ?",
    )
    .bind(start)
    .bind(start)
    .bind(start)
    .fetch_one(pool)
    .await?;

    let decks_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM decks")
        .fetch_one(pool)
        .await?;
    let cards_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM cards")
        .fetch_one(pool)
        .await?;
    let daily = sqlx::query_as::<_, DailyOverview>(
        "SELECT DATE(a.answered_at) AS date,
                COUNT(*) AS answers,
                CAST(COALESCE(SUM(a.is_correct), 0) AS SIGNED) AS correct,
                AVG(CAST(a.elapsed_sec AS DOUBLE)) AS average_answer_seconds,
                AVG(CASE WHEN a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS correct_answer_seconds,
                AVG(CASE WHEN NOT a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS incorrect_answer_seconds,
                COUNT(DISTINCT ss.user_id) AS active_users
         FROM answers a
         JOIN study_sessions ss ON ss.session_id=a.session_id
         WHERE a.answered_at >= ?
         GROUP BY DATE(a.answered_at)
         ORDER BY date",
    )
    .bind(start)
    .fetch_all(pool)
    .await?;

    Ok(Overview {
        period_days: days,
        users_total,
        users_active,
        users_new,
        answers_total,
        sessions_total,
        accuracy_percent: percent(correct, answers_total),
        average_answer_seconds: avg.unwrap_or(0.0),
        correct_answer_seconds: correct_avg.unwrap_or(0.0),
        incorrect_answer_seconds: incorrect_avg.unwrap_or(0.0),
        decks_total,
        cards_total,
        daily,
    })
}

pub async fn users(
    pool: &MySqlPool,
    days: u32,
    pagination: Pagination,
) -> sqlx::Result<Page<UserSummary>> {
    let start = since(days);
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    let items = sqlx::query_as::<_, UserSummary>(
        "SELECT u.user_id AS id, u.username, u.display_name, u.created_at,
                COUNT(a.session_id) AS answers,
                CAST(COALESCE(SUM(a.is_correct), 0) AS SIGNED) AS correct,
                COUNT(DISTINCT a.session_id) AS sessions,
                AVG(CAST(a.elapsed_sec AS DOUBLE)) AS average_answer_seconds,
                AVG(CASE WHEN a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS correct_answer_seconds,
                AVG(CASE WHEN NOT a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS incorrect_answer_seconds,
                MAX(a.answered_at) AS last_activity_at
         FROM users u
         LEFT JOIN study_sessions ss ON ss.user_id=u.user_id
         LEFT JOIN answers a ON a.session_id=ss.session_id AND a.answered_at >= ?
         GROUP BY u.user_id, u.username, u.display_name, u.created_at
         ORDER BY answers DESC, u.user_id DESC
         LIMIT ? OFFSET ?",
    )
    .bind(start)
    .bind(pagination.limit())
    .bind(pagination.offset())
    .fetch_all(pool)
    .await?;
    Ok(pagination.finish(items, total as u64))
}

pub async fn user(pool: &MySqlPool, user_id: u64, days: u32) -> sqlx::Result<Option<UserDetail>> {
    let start = since(days);
    let user = sqlx::query_as::<_, UserSummary>(
        "SELECT u.user_id AS id, u.username, u.display_name, u.created_at,
                COUNT(a.session_id) AS answers,
                CAST(COALESCE(SUM(a.is_correct), 0) AS SIGNED) AS correct,
                COUNT(DISTINCT a.session_id) AS sessions,
                AVG(CAST(a.elapsed_sec AS DOUBLE)) AS average_answer_seconds,
                AVG(CASE WHEN a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS correct_answer_seconds,
                AVG(CASE WHEN NOT a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS incorrect_answer_seconds,
                MAX(a.answered_at) AS last_activity_at
         FROM users u
         LEFT JOIN study_sessions ss ON ss.user_id=u.user_id
         LEFT JOIN answers a ON a.session_id=ss.session_id AND a.answered_at >= ?
         WHERE u.user_id=?
         GROUP BY u.user_id, u.username, u.display_name, u.created_at",
    )
    .bind(start)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    let Some(user) = user else { return Ok(None) };

    let daily = sqlx::query_as::<_, UserDaily>(
        "SELECT DATE(a.answered_at) AS date,
                COUNT(*) AS answers,
                CAST(COALESCE(SUM(a.is_correct), 0) AS SIGNED) AS correct,
                AVG(CAST(a.elapsed_sec AS DOUBLE)) AS average_answer_seconds,
                AVG(CASE WHEN a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS correct_answer_seconds,
                AVG(CASE WHEN NOT a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END) AS incorrect_answer_seconds,
                COUNT(DISTINCT a.session_id) AS sessions
         FROM answers a
         JOIN study_sessions ss ON ss.session_id=a.session_id
         WHERE ss.user_id=? AND a.answered_at >= ?
         GROUP BY DATE(a.answered_at)
         ORDER BY date",
    )
    .bind(user_id)
    .bind(start)
    .fetch_all(pool)
    .await?;
    let difficult_cards = sqlx::query_as::<_, DifficultCard>(
        "SELECT b.card_id,
                COALESCE((SELECT asset.body FROM blocks card_block
                          JOIN assets asset ON asset.asset_id=card_block.asset_id
                          WHERE card_block.card_id=b.card_id AND asset.kind='TEXT'
                          ORDER BY card_block.position LIMIT 1),
                         CONCAT('Карточка #', b.card_id)) AS label,
                COUNT(*) AS attempts,
                CAST(SUM(NOT a.is_correct) AS SIGNED) AS errors,
                AVG(CAST(a.elapsed_sec AS DOUBLE)) AS average_answer_seconds
         FROM answers a
         JOIN study_sessions ss ON ss.session_id=a.session_id
         JOIN blocks b ON b.block_id=a.block_id
         WHERE ss.user_id=? AND a.answered_at >= ?
         GROUP BY b.card_id
         HAVING errors > 0
         ORDER BY errors DESC, attempts DESC
         LIMIT 10",
    )
    .bind(user_id)
    .bind(start)
    .fetch_all(pool)
    .await?;

    Ok(Some(UserDetail {
        user,
        period_days: days,
        daily,
        difficult_cards,
    }))
}

fn percent(correct: i64, total: i64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (correct as f64 * 100.0) / total as f64
    }
}
