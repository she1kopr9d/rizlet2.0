use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct Permission {
    pub id: u64,
    pub code: String,
    pub verbose_name: String,
}
