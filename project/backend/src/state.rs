use crate::cache::Cache;
use crate::configs::app::AppConfig;
use crate::email::Mailer;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: sqlx::MySqlPool,
    pub mailer: Mailer,
    pub cache: Arc<dyn Cache>,
}
