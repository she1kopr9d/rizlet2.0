mod api;
mod common;
mod configs;
mod email;
mod models;
mod rbac;
mod repositories;
mod services;
mod state;
mod utils;

use axum::{
    Router,
    http::{HeaderValue, Method, header},
};
use chrono::Timelike;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use configs::app::AppConfig;
use configs::database::DatabaseConfig;
use configs::email::EmailConfig;
use configs::jwt::JwtConfig;
use sqlx::mysql::MySqlPoolOptions;
use state::{AppState, BuildInfo};
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt};
use utils::cache::{Cache, InMemoryCache};

fn init_config() -> Result<AppConfig, Box<dyn std::error::Error + Send + Sync>> {
    if let Err(e) = dotenvy::dotenv() {
        tracing::warn!(?e, "Не удалось загрузить .env");
    }
    let database: DatabaseConfig = envy::prefixed("DB_").from_env()?;
    let email: EmailConfig = envy::prefixed("SMTP_").from_env()?;
    let jwt: JwtConfig = envy::prefixed("JWT_").from_env()?;
    Ok(AppConfig {
        database,
        email,
        jwt,
    })
}

async fn init(
    started_at: chrono::DateTime<chrono::Utc>,
) -> Result<AppState, Box<dyn std::error::Error + Send + Sync>> {
    let config = init_config()?;
    let build_info = BuildInfo::from_environment(started_at);
    info!("<DI:config> started");

    let db = MySqlPoolOptions::new()
        .max_connections(5)
        .connect_with(config.database.connect_options())
        .await?;
    info!("<DI:db> started");
    let streak_users = crate::repositories::streaks::recalculate_all(&db).await?;
    info!(users = streak_users, "Daily activity streaks recalculated");
    let streak_db = db.clone();
    tokio::spawn(async move {
        loop {
            let now = chrono::Utc::now();
            let seconds_until_midnight = 86_400 - now.time().num_seconds_from_midnight() as u64;
            tokio::time::sleep(std::time::Duration::from_secs(seconds_until_midnight + 1)).await;
            match crate::repositories::streaks::recalculate_all(&streak_db).await {
                Ok(users) => info!(users, "Daily activity streaks recalculated at UTC midnight"),
                Err(error) => tracing::error!(%error, "Daily activity streak recalculation failed"),
            }
        }
    });

    crate::rbac::permissions::validate_registry()
        .map_err(|e| format!("Permission registry invalid: {e}"))?;

    let synced = crate::repositories::rbac_repo::sync_permissions(&db)
        .await
        .map_err(|e| format!("sync_permissions failed: {e}"))?;

    info!("<DI:rbac> permissions synced: {synced} total");

    let mailer = crate::email::Mailer::new(&config.email)?;
    info!("<DI:mailer> started");

    let memory = Arc::new(InMemoryCache::new());
    let cache: Arc<dyn Cache> = memory.clone();

    let cleanup_memory = memory.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tick.tick().await;
            cleanup_memory.cleanup();
        }
    });
    info!("<DI:cache> started");

    Ok(AppState {
        config: Arc::new(config),
        db,
        mailer,
        cache,
        build_info,
    })
}

fn build_cors() -> CorsLayer {
    let allowed_origins: Vec<HeaderValue> = std::env::var("ALLOWED_ORIGINS")
        .unwrap_or_else(|_| {
            "http://localhost,http://localhost:5173,http://localhost:3000".to_string()
        })
        .split(',')
        .filter_map(|s| s.trim().parse::<HeaderValue>().ok())
        .collect();

    CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT])
        .allow_origin(allowed_origins)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let started_at = chrono::Utc::now();
    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let state = init(started_at).await?;

    let app = Router::new()
        .nest("/api/v1", api::v1::router())
        .layer(axum::middleware::map_response(
            api::error::normalize_rejection,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(build_cors())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await?;
    info!("Backend running on http://0.0.0.0:8000/api/v1/");

    axum::serve(listener, app).await?;
    Ok(())
}
