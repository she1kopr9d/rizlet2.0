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

#[test]
fn learning_settings_page_keeps_decimal_strings_and_metadata() {
    use crate::{api::dto::learning::LearningSettingsDto, models::learning::LearningSettings};
    use rust_decimal::Decimal;

    let settings = LearningSettings {
        user_id: 7,
        avg_time_sec: Decimal::new(1_250, 3),
        time_factor: Decimal::new(2_000, 3),
        iterations: 3,
        pass_threshold: Decimal::new(8_500, 4),
    };
    let page = Pagination::new(2, 1).unwrap().finish(vec![settings], 3);
    let response: ApiResponse<Vec<LearningSettingsDto>> = page.map(Into::into).into();

    assert_eq!(
        serde_json::to_value(response).unwrap(),
        json!({
            "data": [{
                "user_id": 7,
                "avg_time_sec": "1.250",
                "time_factor": "2.000",
                "iterations": 3,
                "pass_threshold": "0.8500"
            }],
            "meta": {"page": 2, "per_page": 1, "total": 3, "total_pages": 3,
                     "has_next": true, "has_prev": true}
        })
    );
}

#[test]
fn started_module_keeps_preview_fields_at_top_level() {
    use crate::{api::dto::learning::StartedModule, services::learning as study};

    let started = study::StartedModule {
        module_id: 11,
        preview: study::ModulePreview {
            deck_id: 5,
            deck_title: "Путешествия".into(),
            meaning_count: 7,
            iterations: 3,
            avg_time_sec: 5.0,
            max_answer_seconds: 10.0,
            pass_threshold: 0.8,
            estimated_seconds: 140,
            lesson_sizes: vec![7],
            exam_size: 7,
        },
    };

    let response = ApiResponse::ok(StartedModule::from(started));
    assert_eq!(
        serde_json::to_value(response).unwrap(),
        json!({"data": {
            "module_id": 11, "deck_id": 5, "deck_title": "Путешествия", "meaning_count": 7,
            "iterations": 3, "avg_time_sec": 5.0, "max_answer_seconds": 10.0, "pass_threshold": 0.8,
            "estimated_seconds": 140, "lesson_sizes": [7], "exam_size": 7
        }})
    );
}

#[tokio::test]
#[ignore = "requires RIZLET_TEST_DATABASE_URL pointing to an isolated MySQL 8 database"]
async fn mysql_pagination() {
    use crate::repositories::rbac_repo::{list_permissions, list_roles};
    let url = std::env::var("RIZLET_TEST_DATABASE_URL").unwrap();

    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    for sql in [
        "CREATE TEMPORARY TABLE roles (role_id BIGINT UNSIGNED PRIMARY KEY, name VARCHAR(80))",
        "CREATE TEMPORARY TABLE permissions (permission_id BIGINT UNSIGNED PRIMARY KEY, code VARCHAR(80), name VARCHAR(120))",
        "CREATE TEMPORARY TABLE role_permissions (role_id BIGINT UNSIGNED, permission_id BIGINT UNSIGNED)",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let first = Pagination::new(1, 1).unwrap();
    let empty = list_roles(&pool, first).await.unwrap();
    assert_eq!(empty.meta.total_pages, 0);
    assert!(!empty.meta.has_next && !empty.meta.has_prev);
    for sql in [
        "INSERT INTO roles VALUES (1,'admin'), (2,'Пользователь')",
        "INSERT INTO permissions VALUES (1,'users.read','Read'), (2,'roles.manage','Roles')",
        "INSERT INTO role_permissions(role_id,permission_id) VALUES (1,1), (1,2)",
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
    let permissions = list_permissions(&pool, second, None, false).await.unwrap();
    assert_eq!(permissions.items[0].code, "users.read");
    assert_eq!(permissions.meta.total_pages, 2);
    assert!(!permissions.meta.has_next);
    let beyond = list_permissions(&pool, Pagination::new(3, 1).unwrap(), None, false)
        .await
        .unwrap();
    assert!(beyond.items.is_empty());
    assert_eq!(beyond.meta.total, 2);
    pool.close().await;
}

#[tokio::test]
#[ignore = "requires RIZLET_TEST_DATABASE_URL pointing to an isolated MySQL 8 database"]
async fn mysql_admin_users() {
    use crate::{
        configs::{app::AppConfig, database::DatabaseConfig, email::EmailConfig, jwt::JwtConfig},
        email::Mailer,
        services::jwt,
        state::AppState,
        utils::cache::InMemoryCache,
    };
    use std::sync::Arc;
    let url = std::env::var("RIZLET_TEST_DATABASE_URL").unwrap();
    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, String>("SELECT DATABASE()")
            .fetch_one(&pool)
            .await
            .unwrap(),
        "rizlet_test"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
            .fetch_one(&pool)
            .await
            .unwrap(),
        0,
        "use a fresh test schema"
    );
    for sql in [
        "INSERT INTO roles(role_id,name) VALUES (1,'admin'), (2,'Пользователь')",
        "INSERT INTO users (user_id, username, display_name, email, password_hash) VALUES (1,'alice','Alice','alice@example.com','test'),(2,'bob','Bob','bob@example.com','test'),(3,'robert','Robert','robert@example.com','test')",
        "INSERT INTO permissions VALUES (1,'users.read','Read'),(2,'users.write','Write'),(3,'admin.panel','Admin'),(4,'content.manage','Content')",
        "INSERT INTO role_permissions(role_id,permission_id) VALUES (1,1),(1,2),(1,3),(1,4),(2,1),(2,3)",
        "INSERT INTO user_roles(user_id,role_id) VALUES (1,1),(2,2)",
        "INSERT INTO refresh_tokens(token_id,user_id,token_hash,expires_at) SELECT user_id,user_id,random_bytes(32),now()+interval 1 day FROM users",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let email = EmailConfig {
        server: "localhost".into(),
        port: 465,
        username: "test".into(),
        password: "test".into(),
        from: "test@example.com".into(),
    };
    let mailer = Mailer::new(&email).unwrap();
    let config = AppConfig {
        database: DatabaseConfig {
            host: "localhost".into(),
            port: 3306,
            user: "test".into(),
            password: "test".into(),
            database: "test".into(),
        },
        email,
        jwt: JwtConfig {
            secret: "local test signing configuration only".into(),
            access_ttl_secs: 60,
            refresh_ttl_days: 1,
        },
    };
    let secret = config.jwt.secret.clone();
    let state = AppState {
        config: Arc::new(config),
        db: pool.clone(),
        mailer,
        cache: Arc::new(InMemoryCache::new()),
        build_info: crate::state::BuildInfo::from_environment(chrono::Utc::now()),
    };
    check_registration(&state).await;
    check_profile(&state, &secret).await;
    let started_at = state.build_info.started_at;
    let app = crate::api::v1::router().with_state(state);
    let send = |actor, method: &'static str, path: &str, payload: serde_json::Value| {
        let path = path.to_owned();
        let app = app.clone();
        let token = jwt::encode_access(actor, actor, &secret, 60).unwrap();
        async move {
            let req = Request::builder()
                .method(method)
                .uri(path)
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap();
            let response = app.oneshot(req).await.unwrap();
            let status = response.status().as_u16();
            let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
            (
                status,
                serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null),
            )
        }
    };
    assert_eq!(send(3, "GET", "/admin/catalog", Value::Null).await.0, 403);
    assert_eq!(
        send(3, "GET", "/admin/learning/users/1", Value::Null)
            .await
            .0,
        403
    );
    let (status, build) = send(1, "GET", "/admin/build-info", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(build["data"]["started_at"], json!(started_at));
    assert_eq!(
        send(2, "GET", "/admin/build-info", Value::Null).await.0,
        200
    );
    assert_eq!(
        send(3, "GET", "/admin/build-info", Value::Null).await.0,
        403
    );

    for sql in [
        "INSERT INTO languages(code,name,native_name) VALUES ('it','Italian','Italiano'),('ru','Russian','Русский')",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    assert_eq!(
        send(
            1,
            "PUT",
            "/admin/catalog/tags",
            json!({"slug":"basics","name":"Basics"})
        )
        .await
        .0,
        204
    );
    let (status, deck) = send(1, "POST", "/admin/decks", json!({"owner_id":1,"title":"Test","source_code":"it","target_code":"ru","is_public":false})).await;
    assert_eq!(status, 201);
    assert_eq!(deck["data"], 1);
    assert_eq!(
        send(
            1,
            "POST",
            "/admin/decks/1/cards",
            json!({"term":"mela","translation":"яблоко"})
        )
        .await
        .0,
        204
    );
    assert_eq!(
        send(1, "PUT", "/admin/decks/1/tags/basics", Value::Null)
            .await
            .0,
        204
    );
    assert_eq!(
        send(1, "PUT", "/admin/decks/1/tags/basics", Value::Null)
            .await
            .0,
        204
    );
    let (status, details) = send(1, "GET", "/admin/decks/1", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(details["data"]["cards"][0]["translation"], "яблоко");
    assert_eq!(details["data"]["tags"][0]["slug"], "basics");
    assert_eq!(
        send(
            1,
            "PUT",
            "/decks/1",
            json!({"title":"Edited","source_code":"it","target_code":"ru","is_public":true})
        )
        .await
        .0,
        204
    );
    let (status, deck) = send(1, "GET", "/decks/1", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(deck["data"]["deck"]["title"], "Edited");
    assert_eq!(
        send(
            2,
            "PUT",
            "/decks/1",
            json!({"title":"Not mine","source_code":"it","target_code":"ru","is_public":true})
        )
        .await
        .0,
        404
    );
    let stats = json!({"exam_streak":2,"max_exam_streak":3,"day_streak":0,"max_day_streak":0,"skips_left":1,"last_activity_date":null});
    assert_eq!(
        send(2, "PUT", "/admin/learning/users/2/stats", stats.clone())
            .await
            .0,
        403
    );
    assert_eq!(
        send(1, "PUT", "/admin/learning/users/2/stats", stats)
            .await
            .0,
        200
    );
    assert_eq!(send(1, "PUT", "/admin/learning/users/2/settings", json!({"avg_time_sec":"15.25","time_factor":"9","iterations":6,"pass_threshold":"0.825"})).await.0, 200);
    let (status, learner) = send(1, "GET", "/admin/learning/users/2", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(learner["data"]["stats"]["exam_streak"], 2);
    assert_eq!(learner["data"]["settings"]["pass_threshold"], "0.8250");
    for sql in [
        "INSERT INTO modules(module_id,user_id,position,title,avg_time_sec,time_factor,iterations) VALUES (1,2,1,'Intro',20,9,6)",
        "INSERT INTO module_decks(module_id,deck_id) VALUES (1,1)",
        "INSERT INTO lessons(lesson_id,module_id,position) VALUES (1,1,1),(2,1,2),(3,1,3)",
        "INSERT INTO lesson_tasks(lesson_id,position,block_id) VALUES (1,1,2),(2,1,2),(3,1,2)",
        "INSERT INTO study_sessions(session_id,user_id,lesson_id) VALUES (1,2,1)",
        "INSERT INTO answers(session_id,sequence_no,block_id,response_text,elapsed_sec,is_correct,quality,weight_used) VALUES (1,1,2,'яблоко',4,1,5,1)",
        "INSERT INTO block_progress(user_id,block_id,state,current_weight) VALUES (2,2,'LEARNING',1)",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let (status, module) = send(1, "GET", "/admin/learning/modules/1", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(module["data"]["exam"]["pass_threshold"], "0.8250");
    assert_eq!(module["data"]["tasks"][0]["block_id"], 2);
    let (status, plans) = send(2, "GET", "/learning/modules", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(plans["data"][0]["lesson_count"], 3);
    let (status, plan) = send(2, "GET", "/learning/modules/1", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(plan["data"]["lessons"][0]["task_count"], 1);
    assert_eq!(plan["data"]["lessons"][0]["is_available"], true);
    assert_eq!(plan["data"]["lessons"][1]["is_available"], false);
    assert_eq!(
        send(2, "GET", "/learning/lessons/2", Value::Null).await.0,
        404
    );
    assert_eq!(
        send(2, "POST", "/learning/lessons/2/complete", Value::Null)
            .await
            .0,
        409
    );
    assert_eq!(
        send(2, "POST", "/learning/lessons/1/complete", Value::Null)
            .await
            .0,
        204
    );
    let (status, lesson) = send(2, "GET", "/learning/lessons/1", Value::Null).await;
    assert_eq!(status, 200);
    let task = &lesson["data"]["tasks"][0];
    assert_eq!(task["exercise_type"], "write_source_to_target");
    assert_eq!(task["prompt"], "mela");
    assert!(task.get("term").is_none());
    assert_eq!(
        send(1, "GET", "/learning/lessons/1", Value::Null).await.0,
        404
    );
    let response = json!({"response_text":"mela","elapsed_sec":4.0});
    assert_eq!(
        send(
            1,
            "POST",
            "/learning/lessons/2/tasks/1/answer",
            response.clone()
        )
        .await
        .0,
        404
    );
    let (status, lesson) = send(2, "GET", "/learning/lessons/2", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(lesson["data"]["tasks"][0]["prompt"], "яблоко");
    let (status, answer) = send(2, "POST", "/learning/lessons/2/tasks/1/answer", response).await;
    assert_eq!(status, 200);
    assert_eq!(answer["data"]["correct_answer"], "mela");
    assert_eq!(answer["data"]["is_correct"], true);
    assert!(
        !sqlx::query_scalar::<_, bool>(
            "SELECT legacy_exercises FROM study_sessions WHERE lesson_id=2"
        )
        .fetch_one(&pool)
        .await
        .unwrap()
    );
    assert_eq!(
        send(2, "POST", "/learning/lessons/3/complete", Value::Null)
            .await
            .0,
        409
    );
    assert_eq!(
        send(2, "POST", "/learning/lessons/2/complete", Value::Null)
            .await
            .0,
        204
    );
    assert_eq!(
        send(2, "GET", "/learning/lessons/3", Value::Null).await.0,
        200
    );
    let (status, history) = send(2, "GET", "/learning/modules/1/history", Value::Null).await;
    assert_eq!(status, 200);
    let sessions = history["data"]["sessions"].as_array().unwrap();
    let expected_answer = |position| {
        &sessions
            .iter()
            .find(|session| session["lesson_position"] == position)
            .unwrap()["answers"][0]["correct_answer"]
    };
    assert_eq!(expected_answer(1), "яблоко");
    assert_eq!(expected_answer(2), "mela");
    let (status, answers) = send(1, "GET", "/admin/learning/sessions/1/answers", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(answers["data"][0]["response_text"], "яблоко");
    assert_eq!(
        send(3, "GET", "/admin/learning/sessions/1/answers", Value::Null)
            .await
            .0,
        403
    );
    let (status, learner) = send(1, "GET", "/admin/learning/users/2", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(learner["data"]["progress"][0]["state"], "LEARNING");
    let (status, created) = send(
        1,
        "POST",
        "/admin/decks",
        json!({
            "title": "Фрукты на итальянском",
            "creator_id": 3,
            "source_code": "it",
            "target_code": "ru",
            "is_public": false
        }),
    )
    .await;
    assert_eq!(status, 201);
    let fruit_deck_id = created["data"].as_u64().unwrap();
    let (status, library) = send(3, "GET", "/decks/mine", Value::Null).await;
    assert_eq!(status, 200);
    let fruit_deck = library["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|deck| deck["deck_id"] == fruit_deck_id)
        .unwrap();
    assert_eq!(fruit_deck["creator_id"], 3);
    assert_eq!(fruit_deck["owner_id"], 3);
    assert_eq!(fruit_deck["creator_name"], "Robert");

    sqlx::query(
        "UPDATE decks SET creator_id=1, source_code='ru', target_code='it' WHERE deck_id=?",
    )
    .bind(fruit_deck_id)
    .execute(&pool)
    .await
    .unwrap();
    let repair = include_str!("../../../database/scripts/repair_italian_fruit_deck.sql");
    assert_eq!(
        sqlx::query(repair)
            .execute(&pool)
            .await
            .unwrap()
            .rows_affected(),
        1
    );
    let repaired: (u64, u64, String, String) = sqlx::query_as(
        "SELECT creator_id, owner_id, source_code, target_code FROM decks WHERE deck_id=?",
    )
    .bind(fruit_deck_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(repaired, (3, 3, "it".to_owned(), "ru".to_owned()));
    assert_eq!(
        sqlx::query(repair)
            .execute(&pool)
            .await
            .unwrap()
            .rows_affected(),
        0
    );
    sqlx::query("DELETE FROM decks WHERE deck_id=?")
        .bind(fruit_deck_id)
        .execute(&pool)
        .await
        .unwrap();

    let (status, page) = send(1, "GET", "/admin/users?q=bob&per_page=1", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(page["meta"]["total"], 1);
    assert_eq!(page["data"][0]["id"], 2);
    assert!(page["data"][0].get("password_hash").is_none());
    assert_eq!(send(3, "GET", "/admin/users", Value::Null).await.0, 403);
    assert_eq!(
        send(
            2,
            "PATCH",
            "/admin/users/3",
            json!({"email":"updated@example.com"})
        )
        .await
        .0,
        403
    );
    assert_eq!(
        send(
            1,
            "PATCH",
            "/admin/users/3",
            json!({"email":"bob@example.com"})
        )
        .await
        .0,
        409
    );
    assert_eq!(
        send(
            1,
            "PATCH",
            "/admin/users/3",
            json!({"email":"updated@example.com"})
        )
        .await
        .1["data"]["email"],
        "updated@example.com"
    );
    assert_eq!(
        send(1, "DELETE", "/admin/users/1", Value::Null).await.0,
        409
    );
    assert_eq!(
        send(1, "DELETE", "/admin/users/3", Value::Null).await.0,
        204
    );
    assert_eq!(send(1, "GET", "/admin/users/3", Value::Null).await.0, 404);
    check_learning_cycle(&pool, send).await;
    pool.close().await;
}

async fn check_learning_cycle<F>(
    pool: &sqlx::MySqlPool,
    send: impl Fn(u64, &'static str, &str, Value) -> F,
) where
    F: std::future::Future<Output = (u16, Value)>,
{
    const OWNER: u64 = 2;
    const OTHER: u64 = 1;
    let (status, deck) = send(
        OWNER,
        "POST",
        "/decks/mine",
        json!({
            "title": "T9 private deck", "source_code": "it", "target_code": "ru",
            "is_public": false, "cards": [{"term": "libro", "translation": "книга"}]
        }),
    )
    .await;
    assert_eq!(status, 201, "{deck}");
    let deck_id = deck["data"].as_u64().unwrap();
    let deck_path = format!("/decks/{deck_id}");
    assert_eq!(send(OTHER, "GET", &deck_path, Value::Null).await.0, 404);

    let (status, module) = send(
        OWNER,
        "POST",
        "/learning/modules",
        json!({"deck_id": deck_id}),
    )
    .await;
    assert_eq!(status, 201, "{module}");
    let module_id = module["data"]["module_id"].as_u64().unwrap();
    let module_path = format!("/learning/modules/{module_id}");
    let exam_path = format!("{module_path}/exam/start");
    assert_eq!(send(OTHER, "GET", &module_path, Value::Null).await.0, 404);
    assert_eq!(send(OWNER, "POST", &exam_path, json!({})).await.0, 409);
    let (_, plan) = send(OWNER, "GET", &module_path, Value::Null).await;
    let lessons = plan["data"]["lessons"].as_array().unwrap();

    for passed in [false, true] {
        for lesson in lessons {
            let lesson_id = lesson["lesson_id"].as_u64().unwrap();
            let path = format!("/learning/lessons/{lesson_id}");
            let (status, payload) = send(OWNER, "GET", &path, Value::Null).await;
            assert_eq!(status, 200, "{payload}");
            let tasks = payload["data"]["tasks"].as_array().unwrap();
            for task in tasks {
                let position = task["position"].as_u64().unwrap();
                let mode = task["exercise_type"].as_str().unwrap();
                let expected = match mode {
                    "write_target_to_source" | "listen_source" => "libro",
                    "write_source_to_target" | "listen_target" => "книга",
                    _ => panic!("unexpected mode for one card: {mode}"),
                };
                let answer_path = format!("{path}/tasks/{position}/answer");
                let input = json!({"response_text": expected, "elapsed_sec": 1.0});
                let (status, answer) = send(OWNER, "POST", &answer_path, input.clone()).await;
                assert_eq!(status, 200, "{answer}");
                assert_eq!(answer["data"]["is_correct"], true);
                if position == 1 {
                    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM answers")
                        .fetch_one(pool)
                        .await
                        .unwrap();
                    assert_eq!(send(OWNER, "POST", &answer_path, input).await.0, 200);
                    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM answers")
                        .fetch_one(pool)
                        .await
                        .unwrap();
                    assert_eq!(before, after);
                }
            }
            assert_eq!(
                send(OWNER, "POST", &format!("{path}/complete"), Value::Null)
                    .await
                    .0,
                204
            );
        }
        let (status, attempt) = send(OWNER, "POST", &exam_path, json!({})).await;
        assert!(status == 200 || status == 201, "{status}: {attempt}");
        assert_eq!(attempt["data"]["tasks"].as_array().unwrap().len(), 1);
        let block_id = attempt["data"]["tasks"][0]["block_id"].as_u64().unwrap();
        let response = if passed { "книга" } else { "ошибка" };
        let (status, answer) = send(
            OWNER,
            "POST",
            &format!("{module_path}/exam/tasks/1/answer"),
            json!({"response_text": response, "elapsed_sec": 1.0}),
        )
        .await;
        assert_eq!(status, 200, "{answer}");
        let result = &answer["data"]["result"];
        assert_eq!(result["passed"], passed);
        let streak: u32 = sqlx::query_scalar("SELECT exam_streak FROM user_stats WHERE user_id=?")
            .bind(OWNER)
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(streak, u32::from(passed));
        if !passed {
            assert_eq!(send(OWNER, "POST", &exam_path, json!({})).await.0, 409);
            continue;
        }
        let due_date = chrono::Utc::now().date_naive() + chrono::Days::new(21);
        assert_eq!(result["due_date"], json!(due_date));
        let queue_path = "/learning/review";
        assert_eq!(
            send(OWNER, "GET", queue_path, Value::Null).await.1["data"],
            json!([])
        );
        sqlx::query("UPDATE block_progress SET due_date=CURDATE() WHERE user_id=? AND block_id=?")
            .bind(OWNER)
            .bind(block_id)
            .execute(pool)
            .await
            .unwrap();
        let (status, queue) = send(OWNER, "GET", queue_path, Value::Null).await;
        assert_eq!(status, 200, "{queue}");
        assert_eq!(queue["data"][0]["block_id"], block_id);
        assert_eq!(
            send(OTHER, "GET", queue_path, Value::Null).await.1["data"],
            json!([])
        );
        let review_path = format!("{queue_path}/{block_id}/answer");
        let input = json!({"response_text": "книга", "elapsed_sec": 0.0});
        assert_eq!(
            send(OTHER, "POST", &review_path, input.clone()).await.0,
            409
        );
        let (status, review) = send(OWNER, "POST", &review_path, input.clone()).await;
        assert_eq!(status, 200, "{review}");
        assert_eq!(review["data"]["is_correct"], true);
        assert_eq!(review["data"]["old_interval_days"], 21);
        assert!(review["data"]["new_interval_days"].as_u64().unwrap() > 21);
        assert_eq!(send(OWNER, "POST", &review_path, input).await.0, 409);
        assert_eq!(
            send(OWNER, "GET", queue_path, Value::Null).await.1["data"],
            json!([])
        );
    }
    let (status, history) =
        send(OWNER, "GET", &format!("{module_path}/history"), Value::Null).await;
    assert_eq!(status, 200, "{history}");
    let attempts = history["data"]["exam_attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    assert!(attempts.iter().any(|a| a["result"]["passed"] == false));
    assert!(attempts.iter().any(|a| a["result"]["passed"] == true));
}

async fn check_profile(state: &crate::state::AppState, secret: &str) {
    use crate::{
        repositories::{rbac_repo, refresh_token_repo, user_repo},
        services::{auth, jwt, tokens},
    };
    let db = &state.db;
    let user = user_repo::insert(db, "avatar_test", "test@example.org", "test")
        .await
        .unwrap();
    let role = rbac_repo::create_role(db, "avatar_role").await.unwrap();
    rbac_repo::assign_role(db, user.id, role).await.unwrap();
    rbac_repo::add_role_permissions(db, role, &["users.read".into()])
        .await
        .unwrap();
    rbac_repo::rename_role(db, role, "photo").await.unwrap();
    let refresh = tokens::generate_refresh();
    let sid = refresh_token_repo::insert(
        db,
        &tokens::hash_refresh(&refresh),
        user.id,
        chrono::Utc::now() + chrono::Duration::days(1),
    )
    .await
    .unwrap();
    let app = crate::api::v1::router().with_state(state.clone());
    let request = |method: &'static str, path: String, data: Vec<u8>| {
        let token = jwt::encode_access(user.id, sid, secret, 60).unwrap();
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("authorization", format!("Bearer {token}"))
            .body(Body::from(data))
            .unwrap();
        app.clone().oneshot(req)
    };
    let path = "/auth/me/avatar";
    let mut image = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(8, 8)
        .write_to(&mut image, image::ImageFormat::Png)
        .unwrap();
    let mut last = None;
    for _ in 0..2 {
        let res = request("PUT", path.into(), image.get_ref().clone())
            .await
            .unwrap();
        assert_eq!(res.status(), 200);
        let profile = user_repo::find_public_profile(db, "avatar_test")
            .await
            .unwrap()
            .unwrap();
        let asset = profile.avatar_asset_id.unwrap();
        let url = format!("/profiles/avatars/{asset}");
        let res = request("GET", url.clone(), vec![]).await.unwrap();
        assert_eq!(res.status(), 200);
        assert_eq!(res.headers()["content-type"], "image/png");
        if let Some(old) = last {
            assert_eq!(request("GET", old, vec![]).await.unwrap().status(), 404);
        }
        last = Some(url);
    }
    assert_eq!(
        request("PUT", path.into(), vec![1]).await.unwrap().status(),
        422
    );
    assert_eq!(
        request("PUT", path.into(), vec![0; 2097153])
            .await
            .unwrap()
            .status(),
        413
    );
    for route in ["/auth/me", "/auth/sessions", "/profiles/avatar_test"] {
        assert_eq!(
            request("GET", route.into(), vec![]).await.unwrap().status(),
            200
        );
    }
    assert_eq!(
        request("DELETE", path.into(), vec![])
            .await
            .unwrap()
            .status(),
        204
    );
    assert_eq!(
        request("GET", last.unwrap(), vec![])
            .await
            .unwrap()
            .status(),
        404
    );
    let next = auth::refresh(state, &refresh).await.unwrap();
    assert!(auth::refresh(state, &refresh).await.is_err());
    auth::logout(state, &next.refresh_token).await.unwrap();
    rbac_repo::delete_role(db, role).await.unwrap();
    assert!(user_repo::delete(db, user.id).await.unwrap());
}

async fn check_registration(state: &crate::state::AppState) {
    use crate::{
        repositories::{rbac_repo, user_repo},
        services::auth,
    };
    let email = "registration@example.org";
    auth::register(state, "new_user", email, "test-password", true)
        .await
        .unwrap();
    let token = state
        .cache
        .get(&format!("pending_email:{email}"))
        .await
        .unwrap()
        .unwrap();
    let user = auth::verify_email(state, &token).await.unwrap();
    assert_eq!(user.display_name, "new_user");
    assert_eq!(user.avatar_asset_id, None);
    assert_eq!(
        rbac_repo::load_user_role_names(&state.db, user.id)
            .await
            .unwrap(),
        ["Пользователь"]
    );
    for identifier in [email, "new_user"] {
        let challenge = auth::login(state, identifier, "test-password")
            .await
            .unwrap();
        let code = state
            .cache
            .get(&format!("2fa_code:{challenge}"))
            .await
            .unwrap()
            .unwrap();
        let pair = auth::verify_2fa(state, &challenge, &code).await.unwrap();
        assert!(auth::verify_2fa(state, &challenge, &code).await.is_err());
        assert_eq!(
            auth::sessions(state, user.id, Pagination::new(1, 20).unwrap())
                .await
                .unwrap()
                .items
                .len(),
            1
        );
        auth::logout(state, &pair.refresh_token).await.unwrap();
    }
    assert!(user_repo::delete(&state.db, user.id).await.unwrap());
}
