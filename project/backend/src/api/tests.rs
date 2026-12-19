use super::{
    error::{ApiError, normalize_rejection},
    response::{ApiResponse, PaginatedResult},
};
use crate::{common::pagination::Pagination, services::error::ServiceError};
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::Request,
    middleware::map_response,
    routing::{get, post},
};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn list(p: Pagination) -> PaginatedResult<u64> {
    let rows = (0..21)
        .skip(p.offset() as usize)
        .take(p.limit() as usize)
        .collect();
    Ok(p.finish(rows, 21).into())
}

async fn request(method: &str, uri: &str, body: &str) -> (u16, Value) {
    let router = Router::new()
        .route("/items", get(list))
        .route(
            "/echo",
            post(|Json(n): Json<u32>| async move { ApiResponse::ok(n) }),
        )
        .route(
            "/secret",
            get(|| async { ApiError(ServiceError::Internal("hidden".into())) }),
        )
        .layer(map_response(normalize_rejection));
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = router.oneshot(req).await.unwrap();
    let status = res.status().as_u16();
    let bytes = to_bytes(res.into_body(), 8192).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn default_page_and_last_page() {
    let (status, body) = request("GET", "/items", "").await;
    assert_eq!(status, 200);
    assert_eq!(body["data"].as_array().unwrap().len(), 20);
    assert_eq!(
        body["meta"],
        json!({"page":1,"per_page":20,"total":21,"total_pages":2,"has_next":true,"has_prev":false})
    );
    let (_, body) = request("GET", "/items?page=3&per_page=10", "").await;
    assert_eq!(body["data"], json!([20]));
    assert_eq!(body["meta"]["has_next"], false);
    assert_eq!(body["meta"]["has_prev"], true);
    let (_, body) = request("GET", "/items?page=4&per_page=10", "").await;
    assert_eq!(body["data"], json!([]));
}

#[tokio::test]
async fn pagination_validation() {
    for (q, key) in [
        ("page=0", "page"),
        ("per_page=101", "per_page"),
        ("page=abc", "page"),
        ("page=1&page=2", "query"),
        ("per_page=-1", "per_page"),
    ] {
        let (status, body) = request("GET", &format!("/items?{q}"), "").await;
        assert_eq!(status, 422);
        assert!(body["error"]["details"][key].is_string());
    }
}

#[tokio::test]
async fn standard_envelopes() {
    assert_eq!(
        request("POST", "/echo", "42").await,
        (200, json!({"data":42}))
    );
    for (method, path, input, expected) in [
        ("GET", "/unknown", "", 404),
        ("POST", "/items", "", 405),
        ("POST", "/echo", "!", 400),
        ("POST", "/echo", "[]", 422),
        ("GET", "/secret", "", 500),
    ] {
        let (status, body) = request(method, path, input).await;
        assert_eq!(status, expected);
        assert!(body["error"]["code"].is_string());
        assert!(body["error"]["message"].is_string());
        assert!(body["error"]["details"].is_object());
        assert!(!body.to_string().contains("hidden"));
    }
}

#[tokio::test]
#[ignore = "requires RIZLET_TEST_DATABASE_URL pointing to an isolated MySQL 8 database"]
async fn mysql_pagination() {
    use crate::repositories::rbac_repo::{list_permissions, list_roles};
    let url = std::env::var("RIZLET_TEST_DATABASE_URL").unwrap();
    // Temporary tables are scoped to one connection and vanish on close.
    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    for sql in [
        "CREATE TEMPORARY TABLE roles (id INT UNSIGNED PRIMARY KEY, verbose_name VARCHAR(100) NOT NULL)",
        "CREATE TEMPORARY TABLE permissions (id INT UNSIGNED PRIMARY KEY, code VARCHAR(50) NOT NULL, verbose_name VARCHAR(255) NOT NULL)",
        "CREATE TEMPORARY TABLE role_permissions (role_id INT UNSIGNED, permission_id INT UNSIGNED)",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let first = Pagination::new(1, 1).unwrap();
    let empty = list_roles(&pool, first).await.unwrap();
    assert_eq!(empty.meta.total_pages, 0);
    assert!(!empty.meta.has_next && !empty.meta.has_prev);
    for sql in [
        "INSERT INTO roles VALUES (1,'admin'), (2,'user')",
        "INSERT INTO permissions VALUES (1,'users.read','Read'), (2,'roles.manage','Roles')",
        "INSERT INTO role_permissions VALUES (1,1), (1,2)",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let roles = list_roles(&pool, first).await.unwrap();
    assert_eq!(roles.meta.total, 2);
    assert_eq!(roles.items.len(), 1);
    assert_eq!(roles.items[0].permissions, ["roles.manage", "users.read"]);
    let second = Pagination::new(2, 1).unwrap();
    let roles = list_roles(&pool, second).await.unwrap();
    assert_eq!(roles.items[0].id, 2);
    assert!(roles.items[0].permissions.is_empty());
    let permissions = list_permissions(&pool, second).await.unwrap();
    assert_eq!(permissions.items[0].code, "users.read");
    assert_eq!(permissions.meta.total_pages, 2);
    assert!(!permissions.meta.has_next);
    let beyond = list_permissions(&pool, Pagination::new(3, 1).unwrap())
        .await
        .unwrap();
    assert!(beyond.items.is_empty());
    assert_eq!(beyond.meta.total, 2);
    pool.close().await;
}
