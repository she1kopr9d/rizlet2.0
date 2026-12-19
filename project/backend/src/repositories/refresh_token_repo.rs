use chrono::{DateTime, Utc};
use sqlx::MySqlPool;

use crate::models::refresh_token::ActiveRefreshSession;

pub async fn insert(
    pool: &MySqlPool,
    token_hash: &str,
    user_id: u32,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<u32> {
    let result = sqlx::query(
        "INSERT INTO refresh_tokens (token_hash, user_id, expires_at) VALUES (?, ?, ?)",
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(result.last_insert_id() as u32)
}

pub async fn find_active(
    pool: &MySqlPool,
    token_hash: &str,
) -> sqlx::Result<Option<(u32, DateTime<Utc>)>> {
    sqlx::query_as::<_, (u32, DateTime<Utc>)>(
        "SELECT user_id, expires_at FROM refresh_tokens
         WHERE token_hash = ? AND revoked_at IS NULL AND expires_at > NOW()",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
}

pub async fn revoke(pool: &MySqlPool, token_hash: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE token_hash = ? AND revoked_at IS NULL")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_active_for_user(
    pool: &MySqlPool,
    user_id: u32,
) -> sqlx::Result<Vec<ActiveRefreshSession>> {
    sqlx::query_as::<_, ActiveRefreshSession>(
        "SELECT id, created_at, expires_at FROM refresh_tokens
         WHERE user_id = ? AND revoked_at IS NULL AND expires_at > NOW()
         ORDER BY created_at DESC, id DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn revoke_session(pool: &MySqlPool, user_id: u32, session_id: u32) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW()
         WHERE id = ? AND user_id = ? AND revoked_at IS NULL AND expires_at > NOW()",
    )
    .bind(session_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn is_active(pool: &MySqlPool, user_id: u32, session_id: u32) -> sqlx::Result<bool> {
    let exists: Option<(u32,)> = sqlx::query_as(
        "SELECT id FROM refresh_tokens
         WHERE id = ? AND user_id = ? AND revoked_at IS NULL AND expires_at > NOW()",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(exists.is_some())
}
