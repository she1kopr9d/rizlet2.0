use std::sync::Arc;
use crate::configs::app::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: sqlx::MySqlPool,
}