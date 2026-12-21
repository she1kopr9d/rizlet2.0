use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Utc};
use sqlx::{FromRow, MySqlPool};

#[derive(FromRow)]
struct StreakEvent {
    happened_at: NaiveDateTime,
    kind: i64,
}

#[derive(Debug, Clone, Copy)]
struct StreakState {
    current: u32,
    maximum: u32,
    skips_left: u32,
    last_lesson_date: Option<NaiveDate>,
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
    let events: Vec<StreakEvent> = sqlx::query_as(
        "SELECT completed_at AS happened_at, CAST(1 AS SIGNED) AS kind
         FROM lesson_completions WHERE user_id=?
         UNION ALL
         SELECT finished_at AS happened_at, CAST(2 AS SIGNED) AS kind
         FROM study_sessions
         WHERE user_id=? AND exam_module_id IS NOT NULL AND finished_at IS NOT NULL AND passed=0
         ORDER BY happened_at, kind",
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let state = calculate(&events, Utc::now().date_naive());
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
    .execute(pool)
    .await?;
    Ok(())
}

fn calculate(events: &[StreakEvent], today: NaiveDate) -> StreakState {
    let Some(first_day) = events.first().map(|event| event.happened_at.date()) else {
        return StreakState {
            current: 0,
            maximum: 0,
            skips_left: 3,
            last_lesson_date: None,
        };
    };

    let mut state = StreakState {
        current: 0,
        maximum: 0,
        skips_left: 3,
        last_lesson_date: None,
    };
    let mut index = 0;
    let mut day = first_day;
    let mut previous_month = day.month();
    while day <= today {
        if day.month() != previous_month {
            state.skips_left = 3;
            previous_month = day.month();
        }

        if let Some(last_lesson) = state.last_lesson_date {
            if day.signed_duration_since(last_lesson).num_days() >= 2 {
                if state.skips_left > 0 {
                    state.skips_left -= 1;
                } else {
                    state.current = 0;
                }
            }
        }

        while let Some(event) = events.get(index) {
            if event.happened_at.date() != day {
                break;
            }
            match event.kind {
                1 if state.last_lesson_date != Some(day) => {
                    state.current = state.current.saturating_add(1);
                    state.last_lesson_date = Some(day);
                    state.maximum = state.maximum.max(state.current);
                }
                2 => state.current = 0,
                _ => {}
            }
            index += 1;
        }

        let Some(next) = day.checked_add_signed(Duration::days(1)) else {
            break;
        };
        day = next;
    }
    state
}
