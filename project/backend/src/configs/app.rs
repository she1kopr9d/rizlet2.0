use crate::configs::database::DatabaseConfig;
use crate::configs::email::EmailConfig;

#[derive(Debug)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub email: EmailConfig,
}