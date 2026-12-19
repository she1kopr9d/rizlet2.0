use crate::models::user::User;
use sqlx::MySqlPool;

pub async fn find_by_username(pool: &MySqlPool, username: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, email, created_at FROM users WHERE username = ?",
    )
    .bind(username)
    .fetch_optional(pool)
    .await
}

pub async fn find_public_username(pool: &MySqlPool, username: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT username FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(pool)
        .await
}

pub async fn find_by_email(pool: &MySqlPool, email: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, email, created_at FROM users WHERE email = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn find_by_id(pool: &MySqlPool, id: u32) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, email, created_at FROM users WHERE id = ?",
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
    let res = sqlx::query("INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)")
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .execute(pool)
        .await?;

    sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, email, created_at FROM users WHERE id = ?",
    )
    .bind(res.last_insert_id())
    .fetch_one(pool)
    .await
}

pub async fn list(
    pool: &MySqlPool,
    pagination: crate::common::pagination::Pagination,
    search: &str,
) -> sqlx::Result<crate::common::pagination::Page<crate::models::user::AdminUser>> {
    let mut tx = pool.begin().await?;
    let id = search.parse::<u32>().ok();
    // LOCATE treats % and _ as literal search characters.
    let filter = "WHERE ? = '' OR id = ? OR LOCATE(?, username) > 0 OR LOCATE(?, email) > 0";
    let count_sql = format!("SELECT COUNT(*) FROM users {filter}");
    let list_sql = format!(
        "SELECT id, username, email, created_at FROM users {filter} ORDER BY id DESC LIMIT ? OFFSET ?"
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
    id: u32,
) -> sqlx::Result<Option<crate::models::user::AdminUser>> {
    sqlx::query_as("SELECT id, username, email, created_at FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn update_email(
    pool: &MySqlPool,
    id: u32,
    email: &str,
) -> sqlx::Result<Option<crate::models::user::AdminUser>> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE users SET email = ? WHERE id = ?")
        .bind(email)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let user = sqlx::query_as("SELECT id, username, email, created_at FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(user)
}

pub async fn delete(pool: &MySqlPool, id: u32) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() != 0)
}
