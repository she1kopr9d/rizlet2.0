#[derive(Debug)]
pub enum ServiceError {
    Validation(String),
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict(&'static str),
    TooManyRequests,
    Internal(String),
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceError::Validation(m) => write!(f, "Validation: {m}"),
            ServiceError::Unauthorized => write!(f, "Unauthorized"),
            ServiceError::Forbidden => write!(f, "Forbidden"),
            ServiceError::NotFound => write!(f, "Not found"),
            ServiceError::Conflict(m) => write!(f, "Conflict: {m}"),
            ServiceError::TooManyRequests => write!(f, "Too many requests"),
            ServiceError::Internal(m) => write!(f, "Internal: {m}"),
        }
    }
}

impl std::error::Error for ServiceError {}

impl From<sqlx::Error> for ServiceError {
    fn from(e: sqlx::Error) -> Self {
        ServiceError::Internal(e.to_string())
    }
}
