use crate::configs::app::AppConfig;
use crate::email::Mailer;
use crate::utils::cache::Cache;
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: sqlx::MySqlPool,
    pub mailer: Mailer,
    pub cache: Arc<dyn Cache>,
    pub build_info: BuildInfo,
}

#[derive(Clone, Serialize)]
pub struct BuildInfo {
    pub started_at: DateTime<Utc>,
    pub environment: &'static str,
    pub commit: Option<&'static str>,
}

impl BuildInfo {
    pub fn from_environment(started_at: DateTime<Utc>) -> Self {
        Self::new(
            started_at,
            std::env::var("RIZLET_ENVIRONMENT").as_deref().ok(),
            option_env!("RIZLET_BUILD_COMMIT"),
        )
    }

    fn new(
        started_at: DateTime<Utc>,
        environment: Option<&str>,
        commit: Option<&'static str>,
    ) -> Self {
        Self {
            started_at,
            environment: if environment == Some("production") {
                "production"
            } else {
                "local"
            },
            commit: commit.filter(|commit| {
                matches!(commit.len(), 40 | 64)
                    && commit.bytes().all(|byte| byte.is_ascii_hexdigit())
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn build_info_reports_process_start_and_the_embedded_revision() {
        let started_at = "2026-12-21T11:00:00Z".parse().unwrap();
        let revision = "1234567890abcdef1234567890abcdef12345678";
        let info = BuildInfo::new(started_at, Some("production"), Some(revision));

        assert_eq!(
            serde_json::to_value(info).unwrap(),
            json!({"started_at": "2026-12-21T11:00:00Z", "environment": "production", "commit": revision}),
        );
    }

    #[test]
    fn local_builds_can_run_without_a_revision() {
        let info = BuildInfo::new(Utc::now(), None, None);
        assert_eq!(info.environment, "local");
        assert_eq!(info.commit, None);
    }
}
