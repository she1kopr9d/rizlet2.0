use chrono::{DateTime, Utc};
use sqlx::MySqlPool;

pub async fn insert(
    pool: &MySqlPool,
    token_hash: &str,
    user_id: u32,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO refresh_tokens (token_hash, user_id, expires_at) VALUES (?, ?, ?)",
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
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
    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE token_hash = ?")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}