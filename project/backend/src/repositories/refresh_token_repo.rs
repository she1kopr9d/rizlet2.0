use chrono::{DateTime, Utc};
use sqlx::MySqlPool;

use crate::models::refresh_token::ActiveRefreshSession;

pub async fn insert(
    pool: &MySqlPool,
    token_hash: &[u8],
    user_id: u64,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "INSERT INTO refresh_tokens (token_hash, user_id, expires_at) VALUES (?, ?, ?)",
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(result.last_insert_id())
}

pub async fn find_active(
    pool: &MySqlPool,
    token_hash: &[u8],
) -> sqlx::Result<Option<(u64, DateTime<Utc>)>> {
    sqlx::query_as::<_, (u64, DateTime<Utc>)>(
        "SELECT user_id, expires_at FROM refresh_tokens
         WHERE token_hash = ? AND revoked_at IS NULL AND expires_at > NOW(3)",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
}

pub async fn revoke(pool: &MySqlPool, token_hash: &[u8]) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3) WHERE token_hash = ? AND revoked_at IS NULL",
    )
    .bind(token_hash)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_active_for_user(
    pool: &MySqlPool,
    user_id: u64,
) -> sqlx::Result<Vec<ActiveRefreshSession>> {
    sqlx::query_as::<_, ActiveRefreshSession>(
        "SELECT token_id AS id, created_at, expires_at FROM refresh_tokens
         WHERE user_id = ? AND revoked_at IS NULL AND expires_at > NOW(3)
         ORDER BY created_at DESC, token_id DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn revoke_session(pool: &MySqlPool, user_id: u64, session_id: u64) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3)
         WHERE token_id = ? AND user_id = ? AND revoked_at IS NULL AND expires_at > NOW(3)",
    )
    .bind(session_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn is_active(pool: &MySqlPool, user_id: u64, session_id: u64) -> sqlx::Result<bool> {
    let exists: Option<(u64,)> = sqlx::query_as(
        "SELECT token_id FROM refresh_tokens
         WHERE token_id = ? AND user_id = ? AND revoked_at IS NULL AND expires_at > NOW(3)",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(exists.is_some())
}
