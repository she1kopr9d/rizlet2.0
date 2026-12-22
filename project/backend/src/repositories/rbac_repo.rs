use crate::models::permission::Permission;
use crate::models::role::Role;
use crate::rbac::permissions::ALL;
use crate::{
    common::pagination::{Page, Pagination},
    models::role::RoleWithPermissions,
};
use sqlx::MySqlPool;

pub async fn sync_permissions(pool: &MySqlPool) -> sqlx::Result<usize> {
    let mut count = 0;
    for def in ALL {
        sqlx::query(
            "INSERT INTO permissions (code, name)
             VALUES (?, ?)
             ON DUPLICATE KEY UPDATE name = VALUES(name)",
        )
        .bind(def.code)
        .bind(def.verbose_name)
        .execute(pool)
        .await?;
        count += 1;
    }

    let db_codes: Vec<(String,)> = sqlx::query_as("SELECT code FROM permissions")
        .fetch_all(pool)
        .await?;
    let registry: std::collections::HashSet<&'static str> = ALL.iter().map(|p| p.code).collect();
    for (code,) in db_codes {
        if !registry.contains(code.as_str()) {
            tracing::warn!(
                code = %code,
                "Orphan permission in DB (present in DB but not in code registry)"
            );
        }
    }

    Ok(count)
}

pub async fn load_user_permission_codes(
    pool: &MySqlPool,
    user_id: u64,
) -> sqlx::Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT p.code
         FROM permissions p
         JOIN role_permissions rp ON rp.permission_id = p.permission_id
         JOIN user_roles ur ON ur.role_id = rp.role_id
         WHERE ur.user_id = ?",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(c,)| c).collect())
}

pub async fn load_user_role_names(pool: &MySqlPool, user_id: u64) -> sqlx::Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT r.name
         FROM roles r
         JOIN user_roles ur ON ur.role_id = r.role_id
         WHERE ur.user_id = ?",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(n,)| n).collect())
}

pub async fn load_user_roles_brief(
    pool: &MySqlPool,
    user_id: u64,
    page: Pagination,
    available: bool,
) -> sqlx::Result<Page<(u64, String)>> {
    let filter = "FROM roles r WHERE EXISTS(SELECT 1 FROM user_roles ur WHERE ur.user_id=? AND ur.role_id=r.role_id)=?";
    let mut tx = pool.begin().await?;
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {filter}"))
        .bind(user_id)
        .bind(!available)
        .fetch_one(&mut *tx)
        .await?;
    let items = sqlx::query_as(&format!(
        "SELECT r.role_id,r.name {filter} ORDER BY r.role_id LIMIT ? OFFSET ?"
    ))
    .bind(user_id)
    .bind(!available)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(page.finish(items, total as u64))
}

pub async fn find_role_by_name(pool: &MySqlPool, name: &str) -> sqlx::Result<Option<Role>> {
    sqlx::query_as::<_, Role>(
        "SELECT role_id AS id, name AS verbose_name FROM roles WHERE name = ?",
    )
    .bind(name)
    .fetch_optional(pool)
    .await
}

pub async fn find_role_by_id(pool: &MySqlPool, role_id: u64) -> sqlx::Result<Option<Role>> {
    sqlx::query_as::<_, Role>(
        "SELECT role_id AS id, name AS verbose_name FROM roles WHERE role_id = ?",
    )
    .bind(role_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_roles(
    pool: &MySqlPool,
    pagination: Pagination,
) -> sqlx::Result<Page<RoleWithPermissions>> {
    let mut tx = pool.begin().await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM roles")
        .fetch_one(&mut *tx)
        .await?;
    let rows = sqlx::query_as::<_, (u64, String, Option<String>)>(
        "SELECT r.role_id, r.name, p.code
         FROM (SELECT role_id, name FROM roles ORDER BY role_id LIMIT ? OFFSET ?) r
         LEFT JOIN role_permissions rp ON rp.role_id = r.role_id
         LEFT JOIN permissions p ON p.permission_id = rp.permission_id
         ORDER BY r.role_id, p.code",
    )
    .bind(pagination.limit())
    .bind(pagination.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(pagination.finish(group_roles(rows), total as u64))
}

fn group_roles(rows: Vec<(u64, String, Option<String>)>) -> Vec<RoleWithPermissions> {
    let mut roles: Vec<RoleWithPermissions> = Vec::new();
    for (id, verbose_name, code) in rows {
        if let Some(role) = roles.last_mut().filter(|role| role.id == id) {
            role.permissions.extend(code);
        } else {
            roles.push(RoleWithPermissions {
                id,
                verbose_name,
                permissions: code.into_iter().collect(),
            });
        }
    }
    roles
}

pub async fn create_role(pool: &MySqlPool, name: &str) -> sqlx::Result<u64> {
    let res = sqlx::query("INSERT INTO roles (name) VALUES (?)")
        .bind(name)
        .execute(pool)
        .await?;
    Ok(res.last_insert_id())
}

pub async fn rename_role(pool: &MySqlPool, role_id: u64, new_name: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE roles SET name = ? WHERE role_id = ?")
        .bind(new_name)
        .bind(role_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_role(pool: &MySqlPool, role_id: u64) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    for statement in [
        "DELETE FROM user_roles WHERE role_id = ?",
        "DELETE FROM role_permissions WHERE role_id = ?",
        "DELETE FROM roles WHERE role_id = ?",
    ] {
        sqlx::query(statement)
            .bind(role_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn load_role_permissions(pool: &MySqlPool, role_id: u64) -> sqlx::Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT p.code
         FROM permissions p
         JOIN role_permissions rp ON rp.permission_id = p.permission_id
         WHERE rp.role_id = ?
         ORDER BY p.code",
    )
    .bind(role_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(c,)| c).collect())
}

pub async fn add_role_permissions(
    pool: &MySqlPool,
    role_id: u64,
    codes: &[String],
) -> sqlx::Result<()> {
    for code in codes {
        sqlx::query(
            "INSERT IGNORE INTO role_permissions (role_id, permission_id)
             SELECT ?, permission_id FROM permissions WHERE code = ?",
        )
        .bind(role_id)
        .bind(code)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn remove_role_permission(
    pool: &MySqlPool,
    role_id: u64,
    code: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "DELETE rp FROM role_permissions rp
         JOIN permissions p ON p.permission_id = rp.permission_id
         WHERE rp.role_id = ? AND p.code = ?",
    )
    .bind(role_id)
    .bind(code)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn user_ids_with_role(pool: &MySqlPool, role_id: u64) -> sqlx::Result<Vec<u64>> {
    let rows: Vec<(u64,)> = sqlx::query_as("SELECT user_id FROM user_roles WHERE role_id = ?")
        .bind(role_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn assign_role(pool: &MySqlPool, user_id: u64, role_id: u64) -> sqlx::Result<()> {
    sqlx::query("INSERT IGNORE INTO user_roles (user_id, role_id) VALUES (?, ?)")
        .bind(user_id)
        .bind(role_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn unassign_role(pool: &MySqlPool, user_id: u64, role_id: u64) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM user_roles WHERE user_id = ? AND role_id = ?")
        .bind(user_id)
        .bind(role_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_permissions(
    pool: &MySqlPool,
    pagination: Pagination,
    role_id: Option<u64>,
    available: bool,
) -> sqlx::Result<Page<Permission>> {
    let mut tx = pool.begin().await?;

    let filter = "FROM permissions p WHERE ? IS NULL OR EXISTS(
        SELECT 1 FROM role_permissions rp WHERE rp.role_id=? AND rp.permission_id=p.permission_id)=?";
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {filter}"))
        .bind(role_id)
        .bind(role_id)
        .bind(!available)
        .fetch_one(&mut *tx)
        .await?;
    let items = sqlx::query_as(&format!(
        "SELECT permission_id AS id,code,name AS verbose_name {filter} ORDER BY code, permission_id LIMIT ? OFFSET ?"
    ))
    .bind(role_id)
    .bind(role_id)
    .bind(!available)
    .bind(pagination.limit())
    .bind(pagination.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(pagination.finish(items, total as u64))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_roles_without_permissions_and_groups_codes() {
        let roles = group_roles(vec![
            (1, "a".into(), None),
            (2, "b".into(), Some("x".into())),
            (2, "b".into(), Some("y".into())),
        ]);
        assert_eq!(roles.len(), 2);
        assert!(roles[0].permissions.is_empty());
        assert_eq!(roles[1].permissions, ["x", "y"]);
    }
}
