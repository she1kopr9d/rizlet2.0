use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};
use std::collections::BTreeMap;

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
    pub average_weight_used: f64,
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
    pub average_weight_used: Option<f64>,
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
    pub average_weight_used: Option<f64>,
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
    pub average_weight_used: Option<f64>,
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

#[derive(Debug, Serialize)]
pub struct ResearchSummary {
    pub period_days: u32,
    pub daily: Vec<ResearchDaily>,
    pub users: Vec<UserResearchPoint>,
    pub answer_points: Vec<ResearchAnswerPoint>,
}

#[derive(Debug, Serialize)]
pub struct ResearchDaily {
    pub date: NaiveDate,
    pub lessons: i64,
    pub sessions: i64,
    pub passed_exams: i64,
    pub answers: i64,
    pub correct: i64,
    pub average_answer_seconds: Option<f64>,
    pub average_weight_used: Option<f64>,
    pub average_quality: Option<f64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserResearchPoint {
    pub user_id: u64,
    pub username: String,
    pub lessons: i64,
    pub sessions: i64,
    pub answers: i64,
    pub correct: i64,
    pub average_weight_used: Option<f64>,
    pub average_answer_seconds: Option<f64>,
    pub average_quality: Option<f64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ResearchAnswerPoint {
    pub answered_at: DateTime<Utc>,
    pub elapsed_seconds: f64,
    pub weight: f64,
    pub quality: f64,
    pub is_correct: bool,
}

#[derive(Debug, FromRow)]
struct DailyAnswerAggregate {
    date: NaiveDate,
    answers: i64,
    correct: i64,
    average_answer_seconds: Option<f64>,
    average_weight_used: Option<f64>,
    average_quality: Option<f64>,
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
        weight_avg,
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
            AVG(CASE WHEN NOT a.is_correct THEN CAST(a.elapsed_sec AS DOUBLE) END),
            AVG(CAST(a.weight_used AS DOUBLE))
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
                AVG(CAST(a.weight_used AS DOUBLE)) AS average_weight_used,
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
        average_weight_used: weight_avg.unwrap_or(0.0),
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
                AVG(CAST(a.weight_used AS DOUBLE)) AS average_weight_used,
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
                AVG(CAST(a.weight_used AS DOUBLE)) AS average_weight_used,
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
                AVG(CAST(a.weight_used AS DOUBLE)) AS average_weight_used,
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

pub async fn research(pool: &MySqlPool, days: u32) -> sqlx::Result<ResearchSummary> {
    let start = since(days);
    let mut daily = BTreeMap::<NaiveDate, ResearchDaily>::new();
    let mut date = start.date_naive();
    let today = Utc::now().date_naive();
    while date <= today {
        daily.insert(
            date,
            ResearchDaily {
                date,
                lessons: 0,
                sessions: 0,
                passed_exams: 0,
                answers: 0,
                correct: 0,
                average_answer_seconds: None,
                average_weight_used: None,
                average_quality: None,
            },
        );
        let Some(next) = date.succ_opt() else { break };
        date = next;
    }

    let answers = sqlx::query_as::<_, DailyAnswerAggregate>(
        "SELECT DATE(a.answered_at) AS date,
                COUNT(*) AS answers,
                CAST(COALESCE(SUM(a.is_correct), 0) AS SIGNED) AS correct,
                AVG(CAST(a.elapsed_sec AS DOUBLE)) AS average_answer_seconds,
                AVG(CAST(a.weight_used AS DOUBLE)) AS average_weight_used,
                AVG(CAST(a.quality AS DOUBLE)) AS average_quality
         FROM answers a
         WHERE a.answered_at >= ?
         GROUP BY DATE(a.answered_at)
         ORDER BY date",
    )
    .bind(start)
    .fetch_all(pool)
    .await?;
    for row in answers {
        if let Some(day) = daily.get_mut(&row.date) {
            day.answers = row.answers;
            day.correct = row.correct;
            day.average_answer_seconds = row.average_answer_seconds;
            day.average_weight_used = row.average_weight_used;
            day.average_quality = row.average_quality;
        }
    }

    let sessions: Vec<(NaiveDate, i64, i64)> = sqlx::query_as(
        "SELECT DATE(started_at) AS date,
                COUNT(*) AS sessions,
                CAST(SUM(CASE WHEN exam_module_id IS NOT NULL AND finished_at IS NOT NULL AND passed=1 THEN 1 ELSE 0 END) AS SIGNED) AS passed_exams
         FROM study_sessions
         WHERE started_at >= ?
         GROUP BY DATE(started_at)
         ORDER BY date",
    )
    .bind(start)
    .fetch_all(pool)
    .await?;
    for (date, sessions, passed_exams) in sessions {
        if let Some(day) = daily.get_mut(&date) {
            day.sessions = sessions;
            day.passed_exams = passed_exams;
        }
    }

    let lessons: Vec<(NaiveDate, i64)> = sqlx::query_as(
        "SELECT DATE(completed_at) AS date, COUNT(*) AS lessons
         FROM lesson_completions
         WHERE completed_at >= ?
         GROUP BY DATE(completed_at)
         ORDER BY date",
    )
    .bind(start)
    .fetch_all(pool)
    .await?;
    for (date, lessons) in lessons {
        if let Some(day) = daily.get_mut(&date) {
            day.lessons = lessons;
        }
    }

    let users = sqlx::query_as::<_, UserResearchPoint>(
        "SELECT u.user_id, u.username,
                COALESCE(MAX(lesson_counts.lessons), 0) AS lessons,
                COALESCE(MAX(session_counts.sessions), 0) AS sessions,
                COALESCE(MAX(answer_stats.answers), 0) AS answers,
                CAST(COALESCE(MAX(answer_stats.correct), 0) AS SIGNED) AS correct,
                MAX(answer_stats.average_weight_used) AS average_weight_used,
                MAX(answer_stats.average_answer_seconds) AS average_answer_seconds,
                MAX(answer_stats.average_quality) AS average_quality
         FROM users u
         LEFT JOIN (
             SELECT user_id, COUNT(*) AS sessions FROM study_sessions
             WHERE started_at >= ? GROUP BY user_id
         ) session_counts ON session_counts.user_id=u.user_id
         LEFT JOIN (
             SELECT ss.user_id, COUNT(*) AS answers,
                    CAST(COALESCE(SUM(a.is_correct),0) AS SIGNED) AS correct,
                    AVG(CAST(a.weight_used AS DOUBLE)) AS average_weight_used,
                    AVG(CAST(a.elapsed_sec AS DOUBLE)) AS average_answer_seconds,
                    AVG(CAST(a.quality AS DOUBLE)) AS average_quality
             FROM study_sessions ss JOIN answers a ON a.session_id=ss.session_id
             WHERE a.answered_at >= ? GROUP BY ss.user_id
         ) answer_stats ON answer_stats.user_id=u.user_id
         LEFT JOIN (
             SELECT user_id, COUNT(*) AS lessons
             FROM lesson_completions WHERE completed_at >= ? GROUP BY user_id
         ) lesson_counts ON lesson_counts.user_id=u.user_id
         GROUP BY u.user_id, u.username
         HAVING sessions > 0 OR answers > 0 OR lessons > 0
         ORDER BY answers DESC, lessons DESC, u.user_id
         LIMIT 200",
    )
    .bind(start)
    .bind(start)
    .bind(start)
    .fetch_all(pool)
    .await?;

    let answer_points = sqlx::query_as::<_, ResearchAnswerPoint>(
        "SELECT a.answered_at,
                CAST(a.elapsed_sec AS DOUBLE) AS elapsed_seconds,
                CAST(a.weight_used AS DOUBLE) AS weight,
                CAST(a.quality AS DOUBLE) AS quality,
                a.is_correct
         FROM answers a
         WHERE a.answered_at >= ?
         ORDER BY a.answered_at, a.session_id, a.sequence_no",
    )
    .bind(start)
    .fetch_all(pool)
    .await?;

    Ok(ResearchSummary {
        period_days: days,
        daily: daily.into_values().collect(),
        users,
        answer_points,
    })
}

fn percent(correct: i64, total: i64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (correct as f64 * 100.0) / total as f64
    }
}
