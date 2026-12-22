use crate::models::user::ActivityDay;
use crate::models::user::User;
use chrono::Utc;
use sqlx::MySqlPool;

pub async fn find_by_username(pool: &MySqlPool, username: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT user_id AS id, display_name, avatar_asset_id, username, password_hash, email, created_at
        FROM users
        WHERE username = ?",
    )
    .bind(username)
    .fetch_optional(pool)
    .await
}

pub async fn find_public_profile(
    pool: &MySqlPool,
    username: &str,
) -> sqlx::Result<Option<crate::models::user::PublicProfile>> {
    let profile:Option<crate::models::user::PublicProfile>=sqlx::query_as(
        "SELECT u.username,u.display_name,u.avatar_asset_id,u.created_at,
        (SELECT COUNT(*) FROM decks d WHERE d.creator_id=u.user_id AND d.owner_id=u.user_id AND d.is_public=1) public_deck_count,
        (SELECT COUNT(*) FROM cards c JOIN decks d USING(deck_id) WHERE d.creator_id=u.user_id AND d.owner_id=u.user_id AND d.is_public=1) public_card_count,
        CAST(COALESCE(us.day_streak,0) AS SIGNED) day_streak
        FROM users u LEFT JOIN user_stats us USING(user_id) WHERE u.username=?",
    )
        .bind(username)
        .fetch_optional(pool)
        .await?;
    Ok(profile)
}

pub async fn max_day_streak(pool: &MySqlPool, user_id: u64) -> sqlx::Result<u32> {
    let value = sqlx::query_scalar::<_, i64>(
        "SELECT CAST(COALESCE(MAX(max_day_streak),0) AS SIGNED) FROM user_stats WHERE user_id=?",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .unwrap_or(0);
    Ok(u32::try_from(value.max(0)).unwrap_or(u32::MAX))
}

pub async fn activity_days(pool: &MySqlPool, user_id: u64) -> sqlx::Result<Vec<ActivityDay>> {
    sqlx::query_as::<_, ActivityDay>(
        "SELECT DATE(started_at) AS date,
                CAST(COUNT(*) AS SIGNED) AS sessions,
                CAST(SUM(CASE WHEN exam_module_id IS NOT NULL AND finished_at IS NOT NULL AND passed=1 THEN 1 ELSE 0 END) AS SIGNED) AS passed_exams
         FROM study_sessions
         WHERE user_id=? AND started_at >= UTC_DATE() - INTERVAL 370 DAY
         GROUP BY DATE(started_at)
         ORDER BY DATE(started_at)",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn public_activity_days(
    pool: &MySqlPool,
    username: &str,
) -> sqlx::Result<Vec<ActivityDay>> {
    sqlx::query_as::<_, ActivityDay>(
        "SELECT DATE(s.started_at) AS date,
                CAST(COUNT(*) AS SIGNED) AS sessions,
                CAST(SUM(CASE WHEN s.exam_module_id IS NOT NULL AND s.finished_at IS NOT NULL AND s.passed=1 THEN 1 ELSE 0 END) AS SIGNED) AS passed_exams
         FROM study_sessions s JOIN users u USING(user_id)
         WHERE u.username=? AND s.started_at >= UTC_DATE() - INTERVAL 370 DAY
         GROUP BY DATE(s.started_at)
         ORDER BY DATE(s.started_at)",
    )
    .bind(username)
    .fetch_all(pool)
    .await
}

pub async fn find_public_decks(
    pool: &MySqlPool,
    username: &str,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<crate::common::pagination::Page<crate::models::user::PublicDeck>> {
    let mut tx = pool.begin().await?;
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM decks d JOIN users u ON u.user_id=d.creator_id
         WHERE u.username=? AND d.owner_id=u.user_id AND d.is_public=1",
    )
    .bind(username)
    .fetch_one(&mut *tx)
    .await?;
    let items = sqlx::query_as(
        "SELECT d.deck_id,d.title,d.source_code,d.target_code,
        (SELECT COUNT(*) FROM cards c WHERE c.deck_id=d.deck_id) card_count,
        COALESCE((SELECT GROUP_CONCAT(t.name ORDER BY t.name SEPARATOR ', ') FROM deck_tags dt JOIN tags t USING(slug) WHERE dt.deck_id=d.deck_id),'') tags
        FROM decks d JOIN users u ON u.user_id=d.creator_id
        WHERE u.username=? AND d.owner_id=u.user_id AND d.is_public=1
        ORDER BY d.created_at DESC,d.deck_id DESC LIMIT ? OFFSET ?",
    )
    .bind(username)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(page.finish(items, total as u64))
}

pub async fn find_by_email(pool: &MySqlPool, email: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT user_id AS id, display_name, avatar_asset_id, username, password_hash, email, created_at
        FROM users
        WHERE email = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn find_by_id(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT user_id AS id, display_name, avatar_asset_id, username, password_hash, email, created_at
        FROM users
        WHERE user_id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn insert(
    pool: &MySqlPool,
    username: &str,
    email: &str,
    password_hash: &str,
) -> sqlx::Result<User> {
    let res = sqlx::query(
        "INSERT INTO users (username, email, password_hash, display_name) VALUES (?, ?, ?, ?)",
    )
    .bind(username)
    .bind(email)
    .bind(password_hash)
    .bind(username)
    .execute(pool)
    .await?;

    sqlx::query_as::<_, User>(
        "SELECT user_id AS id, display_name, avatar_asset_id, username, password_hash, email, created_at
        FROM users
        WHERE user_id = ?",
    )
    .bind(res
    .last_insert_id())
    .fetch_one(pool)
    .await
}

pub async fn list(
    pool: &MySqlPool,
    pagination: crate::common::pagination::Pagination,
    search: &str,
) -> sqlx::Result<crate::common::pagination::Page<crate::models::user::AdminUser>> {
    let mut tx = pool.begin().await?;
    let id = search.parse::<u64>().ok();

    let filter = "WHERE ? = '' OR user_id = ? OR LOCATE(?, username) > 0 OR LOCATE(?, email) > 0";
    let count_sql = format!("SELECT COUNT(*) FROM users {filter}");
    let list_sql = format!(
        "SELECT user_id AS id, display_name, avatar_asset_id, username, email, created_at
        FROM users {filter}
        ORDER BY user_id DESC
        LIMIT ? OFFSET ?"
    );
    let total: i64 = sqlx::query_scalar(&count_sql)
        .bind(search)
        .bind(id)
        .bind(search)
        .bind(search)
        .fetch_one(&mut *tx)
        .await?;
    let items = sqlx::query_as(&list_sql)
        .bind(search)
        .bind(id)
        .bind(search)
        .bind(search)
        .bind(pagination.limit())
        .bind(pagination.offset())
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(pagination.finish(items, total as u64))
}

pub async fn get_admin_user(
    pool: &MySqlPool,
    id: u64,
) -> sqlx::Result<Option<crate::models::user::AdminUser>> {
    sqlx::query_as(
        "SELECT user_id AS id, display_name, avatar_asset_id, username, email, created_at
        FROM users
        WHERE user_id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn update_email(
    pool: &MySqlPool,
    id: u64,
    email: &str,
) -> sqlx::Result<Option<crate::models::user::AdminUser>> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE users SET email = ? WHERE user_id = ?")
        .bind(email)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let user = sqlx::query_as(
        "SELECT user_id AS id, display_name, avatar_asset_id, username, email, created_at
        FROM users
        WHERE user_id = ?",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(user)
}

pub async fn update_password(
    pool: &MySqlPool,
    user_id: u64,
    password_hash: &str,
) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE users SET password_hash=? WHERE user_id=?")
        .bind(password_hash)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at=NOW(3) WHERE user_id=? AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

pub async fn record_registration_consent(
    pool: &MySqlPool,
    user_id: u64,
    policy_version: &str,
    accepted_at: chrono::DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO personal_data_consents(user_id, policy_version, accepted_at) VALUES (?, ?, ?)",
    )
    .bind(user_id)
    .bind(policy_version)
    .bind(accepted_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete(pool: &MySqlPool, id: u64) -> sqlx::Result<bool> {
    let mut tx = pool.begin().await?;
    replace_avatar(&mut tx, id, None).await?;
    for statement in [
        "DELETE FROM user_roles WHERE user_id = ?",
        "DELETE FROM refresh_tokens WHERE user_id = ?",
        "DELETE FROM learning_settings WHERE user_id = ?",
        "DELETE FROM user_stats WHERE user_id = ?",
    ] {
        sqlx::query(statement).bind(id).execute(&mut *tx).await?;
    }
    let result = sqlx::query("DELETE FROM users WHERE user_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(result.rows_affected() != 0)
}

pub async fn replace_avatar(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    id: u64,
    png: Option<Vec<u8>>,
) -> sqlx::Result<Option<u64>> {
    let old: Option<u64> =
        sqlx::query_scalar("SELECT avatar_asset_id FROM users WHERE user_id = ? FOR UPDATE")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    let new = match png {
        Some(bytes) => Some(
            sqlx::query(
                "INSERT INTO assets (uploader_id, kind, mime_type, file_data)
                VALUES (?, 'PHOTO', 'image/png', ?)",
            )
            .bind(id)
            .bind(bytes)
            .execute(&mut **tx)
            .await?
            .last_insert_id(),
        ),
        None => None,
    };
    sqlx::query("UPDATE users SET avatar_asset_id = ? WHERE user_id = ?")
        .bind(new)
        .bind(id)
        .execute(&mut **tx)
        .await?;
    if let Some(asset) = old {
        sqlx::query(
            "DELETE FROM assets WHERE asset_id = ? AND uploader_id = ?
            AND NOT EXISTS (SELECT 1 FROM blocks WHERE asset_id = ?)",
        )
        .bind(asset)
        .bind(id)
        .bind(asset)
        .execute(&mut **tx)
        .await?;
    }
    Ok(new)
}

pub async fn avatar(pool: &MySqlPool, asset: u64) -> sqlx::Result<Option<(String, Vec<u8>)>> {
    sqlx::query_as(
        "SELECT a.mime_type, a.file_data FROM assets a
        JOIN users u ON u.avatar_asset_id = a.asset_id AND u.user_id = a.uploader_id
        WHERE a.asset_id = ? AND a.kind = 'PHOTO' AND a.file_data IS NOT NULL
          AND a.mime_type IN ('image/png','image/jpeg')",
    )
    .bind(asset)
    .fetch_optional(pool)
    .await
}
