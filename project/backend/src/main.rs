// use axum::{
//     http::{header, HeaderValue, Method},
//     routing::{get, post},
//     Json, Router,
// };
// use serde::Serialize;
// use serde_json::Value;
// use tower_http::cors::CorsLayer;

// #[derive(Serialize)]
// struct HealthResponse {
//     status: String,
//     message: String,
//     timestamp: u64,
// }

// #[derive(Serialize)]
// struct EchoResponse {
//     received: Value,
//     method: String,
// }

// fn now_ts() -> u64 {
//     std::time::SystemTime::now()
//         .duration_since(std::time::UNIX_EPOCH)
//         .map(|d| d.as_secs())
//         .unwrap_or(0)
// }

// async fn health_check() -> Json<HealthResponse> {
//     Json(HealthResponse {
//         message: "Backend is running!".to_string(),
//         status: "ok".to_string(),
//         timestamp: now_ts(),
//     })
// }

// async fn ping() -> Json<HealthResponse> {
//     Json(HealthResponse {
//         message: "pong".to_string(),
//         status: "ok".to_string(),
//         timestamp: now_ts(),
//     })
// }

// async fn echo(Json(payload): Json<Value>) -> Json<EchoResponse> {
//     // Echo возвращает полученный JSON и метод, чтобы фронт мог убедиться,
//     // что тело дошло в целости.
//     Json(EchoResponse {
//         received: payload,
//         method: "POST".to_string(),
//     })
// }

// #[tokio::main]
// async fn main() {
//     // Разрешённые origin'ы вынесены в env: удобно менять при деплое.
//     // Пример: ALLOWED_ORIGINS=http://localhost:3000,https://myapp.com
//     let allowed_origins: Vec<HeaderValue> = std::env::var("ALLOWED_ORIGINS")
//         .unwrap_or_else(|_| {
//             "http://localhost,http://localhost:5173,http://localhost:3000".to_string()
//         })
//         .split(',')
//         .filter_map(|s| s.trim().parse::<HeaderValue>().ok())
//         .collect();

//     let cors = CorsLayer::new()
//         .allow_methods([
//             Method::GET,
//             Method::POST,
//             Method::PUT,
//             Method::PATCH,
//             Method::DELETE,
//             Method::OPTIONS,
//         ])
//         .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT])
//         .allow_origin(allowed_origins);

//     let api = Router::new()
//         .route("/", get(health_check))
//         .route("/health", get(health_check))
//         .route("/ping", get(ping))
//         .route("/echo", post(echo));

//     let app = Router::new().nest("/api/v1", api).layer(cors);

//     let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
//         .await
//         .expect("Failed to bind address");

//     println!("Backend running on http://0.0.0.0:8000/api/v1/");

//     axum::serve(listener, app)
//         .await
//         .expect("Failed to start server");
// }

mod cache;
mod configs;
mod email;
mod models;
mod state;

use std::sync::Arc;
use std::time::Duration;

use configs::app::AppConfig;
use configs::database::DatabaseConfig;
use configs::email::EmailConfig;
use state::AppState;

use cache::{Cache, InMemoryCache};

use sqlx::mysql::MySqlPoolOptions;
use tracing::{info, warn};
use tracing_subscriber::{fmt, EnvFilter};

use crate::email::TwoFactorEmail;


fn init_config() -> Result<AppConfig, Box<dyn std::error::Error + Send + Sync>> {
    dotenvy::dotenv().ok();
    let database: DatabaseConfig = envy::prefixed("DB_").from_env()?;
    let email: EmailConfig = envy::prefixed("SMTP_").from_env()?;
    Ok(AppConfig { database, email })
}

async fn init() -> Result<AppState, Box<dyn std::error::Error + Send + Sync>> {
    let config = init_config()?;
    info!("<DI:config> started");

    let db = MySqlPoolOptions::new()
        .max_connections(5)
        .connect_with(config.database.connect_options())
        .await?;
    info!("<DI:db> started");

    let mailer = crate::email::Mailer::new(&config.email)?;
    info!("<DI:mailer> started");

    let memory = Arc::new(InMemoryCache::new());
    let cache: Arc<dyn Cache> = memory.clone();
    let cleanup_memory = memory.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            cleanup_memory.cleanup();
        }
    });
    info!("<DI:cache> started");

    let state = AppState {
        config: Arc::new(config),
        db: db,
        mailer: mailer,
        cache: cache,
    };

    Ok(state)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let state = init().await?;

    // let users: Vec<User> = sqlx::query_as::<_, User>(
    //     "SELECT id, username, password_hash, email, created_at FROM users"
    // )
    // .fetch_all(&state.db)
    // .await?;

    // info!(count = users.len(), "Пользователей в базе");

    // for user in users {
    //     info!(id = user.id, username = %user.username, "Найден пользователь");
    // }

    // state.mailer.send(&ConfirmationEmail {
    //     to: "arseniy.konoplev@gmail.com",
    //     username: "Тестовый пользователь",
    //     confirmation_url: "https://example.com/confirm?token=abc123",
    // })
    // .await
    // .map_err(|e| e.to_string())?;

    // state.mailer.send(&TwoFactorEmail {
    //     to: "arseniy.konoplev@gmail.com",
    //     username: "Тестовый пользователь",
    //     code: "ABCDEF",
    //     expires_in_minutes: 10,
    // })
    // .await
    // .map_err(|e| e.to_string())?;

    // let key = "demo:hello";
    // state
    //     .cache
    //     .set(key, "world", Duration::from_secs(60))
    //     .await?;

    // if let Some(value) = state.cache.get(key).await? {
    //     info!(key, value, "Прочитали из кэша");
    // }

    // let exists = state.cache.exists(key).await?;
    // info!(key, exists, "Ключ существует?");

    // state.cache.delete(key).await?;
    // info!(key, "Ключ удалён");

    Ok(())
}