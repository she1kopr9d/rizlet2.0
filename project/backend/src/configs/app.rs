use crate::configs::database::DatabaseConfig;
use crate::configs::email::EmailConfig;
use crate::configs::jwt::JwtConfig;

#[derive(Debug)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub email: EmailConfig,
    pub jwt: JwtConfig,
}
