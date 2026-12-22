use crate::models::learning::ReviewQueueItem;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlPool, Transaction};

#[derive(Debug)]
pub struct LockedReview {
    pub prompt: String,
    pub correct_answer: String,
    pub current_weight: Decimal,
    pub state: String,
    pub ease_factor: Decimal,
    pub cycle_count: u32,
    pub interval_days: u32,
    pub due_date: NaiveDate,
    pub avg_time_sec: Decimal,
    pub time_factor: Decimal,
    pub iterations: u8,
    pub pass_threshold: Decimal,
}

pub async fn due_queue(
    db: &MySqlPool,
    user_id: u64,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<crate::common::pagination::Page<ReviewQueueItem>> {
    let filter = "FROM block_progress bp
        JOIN blocks target_block ON target_block.block_id=bp.block_id
            AND target_block.position=2
        JOIN blocks source_block ON source_block.card_id=target_block.card_id
            AND source_block.position=1
        JOIN cards c ON c.card_id=target_block.card_id
        JOIN decks d ON d.deck_id=c.deck_id
        JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        WHERE bp.user_id=? AND bp.state IN ('FREE','MATURE')
            AND bp.due_date<=CURDATE()
            AND source_asset.kind='TEXT' AND target_asset.kind='TEXT'";
    let mut tx = db.begin().await?;
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {filter}"))
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
    let rows: Vec<(u64, String, String, String, String, u32, NaiveDate)> =
        sqlx::query_as(&format!(
            "SELECT bp.block_id,source_asset.body,d.source_code,d.target_code,
            CAST(bp.state AS CHAR CHARACTER SET utf8mb4),bp.interval_days,bp.due_date
{filter}
        ORDER BY bp.due_date,c.position,bp.block_id LIMIT ? OFFSET ?"
        ))
        .bind(user_id)
        .bind(page.limit())
        .bind(page.offset())
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(page.finish(
        rows.into_iter()
            .map(
                |(block_id, prompt, source_code, target_code, state, interval_days, due_date)| {
                    ReviewQueueItem {
                        block_id,
                        prompt,
                        source_code,
                        target_code,
                        state,
                        interval_days,
                        due_date,
                    }
                },
            )
            .collect(),
        total as u64,
    ))
}

pub async fn lock_review(
    tx: &mut Transaction<'_, MySql>,
    user_id: u64,
    block_id: u64,
) -> sqlx::Result<Option<LockedReview>> {
    let row: Option<(
        String,
        String,
        String,
        Decimal,
        Option<Decimal>,
        Option<u32>,
        Option<u32>,
        Option<NaiveDate>,
        Decimal,
        Decimal,
        u8,
        Decimal,
    )> = sqlx::query_as(
        "SELECT source_asset.body,target_asset.body,
            CAST(bp.state AS CHAR CHARACTER SET utf8mb4),bp.current_weight,
            bp.ease_factor,bp.cycle_count,bp.interval_days,bp.due_date,
            settings.avg_time_sec,settings.time_factor,settings.iterations,settings.pass_threshold
        FROM block_progress bp
        JOIN blocks target_block ON target_block.block_id=bp.block_id
            AND target_block.position=2
        JOIN blocks source_block ON source_block.card_id=target_block.card_id
            AND source_block.position=1
        JOIN cards c ON c.card_id=target_block.card_id
        JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        JOIN learning_settings settings ON settings.user_id=bp.user_id
        WHERE bp.user_id=? AND bp.block_id=?
            AND bp.state IN ('FREE','MATURE') AND bp.due_date<=CURDATE()
            AND source_asset.kind='TEXT' AND target_asset.kind='TEXT'
        FOR UPDATE",
    )
    .bind(user_id)
    .bind(block_id)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(
        |(
            prompt,
            correct_answer,
            state,
            current_weight,
            ease_factor,
            cycle_count,
            interval_days,
            due_date,
            avg_time_sec,
            time_factor,
            iterations,
            pass_threshold,
        )|
         -> sqlx::Result<LockedReview> {
            Ok(LockedReview {
                prompt,
                correct_answer,
                current_weight,
                state,
                ease_factor: required(ease_factor, "ease_factor")?,
                cycle_count: required(cycle_count, "cycle_count")?,
                interval_days: required(interval_days, "interval_days")?,
                due_date: required(due_date, "due_date")?,
                avg_time_sec,
                time_factor,
                iterations,
                pass_threshold,
            })
        },
    )
    .transpose()
}

pub async fn save_schedule(
    tx: &mut Transaction<'_, MySql>,
    user_id: u64,
    block_id: u64,
    state: &str,
    ease_factor: Decimal,
    cycle_count: u32,
    interval_days: u32,
    due_date: NaiveDate,
) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE block_progress SET state=?,ease_factor=?,cycle_count=?,interval_days=?,due_date=?
        WHERE user_id=? AND block_id=? AND state IN ('FREE','MATURE') AND due_date<=CURDATE()",
    )
    .bind(state)
    .bind(ease_factor)
    .bind(cycle_count)
    .bind(interval_days)
    .bind(due_date)
    .bind(user_id)
    .bind(block_id)
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected() == 1)
}

fn data_error(message: String) -> sqlx::Error {
    sqlx::Error::Decode(std::io::Error::other(message).into())
}

fn required<T>(value: Option<T>, name: &str) -> sqlx::Result<T> {
    value.ok_or_else(|| data_error(format!("Missing {name} for due review")))
}
