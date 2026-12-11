use std::sync::Arc;
use crate::configs::app::AppConfig;
use crate::email::Mailer;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: sqlx::MySqlPool,
    pub mailer: Mailer,
}