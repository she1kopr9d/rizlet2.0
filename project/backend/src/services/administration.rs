use crate::{
    api::dto::administration::{CardInput, DeckInput, SettingsInput, StatsInput, TagInput},
    common::pagination::{Page, Pagination},
    models::{
        content::{Catalog, Deck, DeckDetails},
        learning::{Answer, LearnerDetails, LearningSettings, ModuleDetails, UserStats},
    },
    repositories::{catalog, learning_admin, user_decks},
    services::error::ServiceError,
};
use rust_decimal::Decimal;
use sqlx::MySqlPool;

fn translate(err: sqlx::Error) -> ServiceError {
    match err {
        sqlx::Error::RowNotFound => ServiceError::NotFound,
        sqlx::Error::Database(ref e) if e.is_foreign_key_violation() => ServiceError::Validation(
            "Связанный пользователь, словарь, язык или тег не найден".into(),
        ),
        sqlx::Error::Database(ref e) if e.is_unique_violation() => {
            ServiceError::Conflict("Такая запись уже существует")
        }
        e => e.into(),
    }
}
fn validate(message: &str) -> ServiceError {
    ServiceError::Validation(message.into())
}

fn text(value: String, max: usize) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max {
        return Err(validate(&format!("Введите от 1 до {max} символов")));
    }
    Ok(value.into())
}
fn language(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.len() != 2 || !value.bytes().all(|c| c.is_ascii_alphabetic()) {
        return Err(validate("Код языка должен состоять из двух латинских букв"));
    }
    Ok(value.to_ascii_lowercase())
}
fn slug(value: &str) -> Result<String, ServiceError> {
    Ok(crate::services::decks::canonical_tag(value)?.0)
}
pub async fn catalog(db: &MySqlPool) -> Result<Catalog, ServiceError> {
    Ok(catalog::catalog(db).await?)
}
pub async fn save_tag(db: &MySqlPool, mut input: TagInput) -> Result<(), ServiceError> {
    input.slug = slug(&input.slug)?;
    input.name = text(input.name, 100)?;
    catalog::save_tag(db, input).await.map_err(translate)
}
pub async fn decks(db: &MySqlPool, page: Pagination) -> Result<Page<Deck>, ServiceError> {
    Ok(catalog::decks(db, page).await?)
}
pub async fn deck(db: &MySqlPool, id: u64, page: Pagination) -> Result<DeckDetails, ServiceError> {
    catalog::deck(db, id, page)
        .await?
        .ok_or(ServiceError::NotFound)
}
pub async fn create_deck(db: &MySqlPool, mut input: DeckInput) -> Result<u64, ServiceError> {
    input.source_code = language(&input.source_code)?;
    input.target_code = language(&input.target_code)?;
    input.title = text(input.title, 255)?;
    catalog::create_deck(db, input).await.map_err(translate)
}
pub async fn delete_deck(db: &MySqlPool, id: u64) -> Result<(), ServiceError> {
    user_decks::delete_deck_as_admin(db, id)
        .await
        .map_err(translate)
}
pub async fn append_card(
    db: &MySqlPool,
    id: u64,
    actor: u64,
    mut input: CardInput,
) -> Result<(), ServiceError> {
    input.term = text(input.term, 2000)?;
    input.translation = text(input.translation, 2000)?;
    catalog::append_card(db, id, actor, input)
        .await
        .map_err(translate)
}
pub async fn attach_tag(db: &MySqlPool, id: u64, value: String) -> Result<(), ServiceError> {
    catalog::attach_tag(db, id, &slug(&value)?)
        .await
        .map_err(translate)
}
pub async fn learner(db: &MySqlPool, id: u64) -> Result<LearnerDetails, ServiceError> {
    learning_admin::learner(db, id).await.map_err(translate)
}
pub async fn save_stats(
    db: &MySqlPool,
    id: u64,
    input: StatsInput,
) -> Result<UserStats, ServiceError> {
    if input.exam_streak > input.max_exam_streak
        || input.day_streak > input.max_day_streak
        || input.skips_left > 3
    {
        return Err(validate(
            "Максимум серии не может быть меньше текущей серии. Допустимо от 0 до 3 пропусков",
        ));
    }
    if input
        .last_activity_date
        .is_some_and(|date| date > chrono::Utc::now().date_naive())
    {
        return Err(validate("Дата активности не может быть в будущем"));
    }
    learning_admin::save_stats(db, id, input)
        .await
        .map_err(translate)
}
pub async fn save_settings(
    db: &MySqlPool,
    id: u64,
    input: SettingsInput,
) -> Result<LearningSettings, ServiceError> {
    let valid_time =
        |v: Decimal| v > Decimal::ZERO && v <= Decimal::new(9_999_999_999, 3) && v.scale() <= 3;
    if !valid_time(input.avg_time_sec)
        || !valid_time(input.time_factor)
        || !(3..=12).contains(&input.iterations)
        || input.pass_threshold < Decimal::ZERO
        || input.pass_threshold > Decimal::ONE
        || input.pass_threshold.scale() > 4
    {
        return Err(validate(
            "Проверьте время, коэффициент, число встреч (3–12) и порог (0–1)",
        ));
    }
    learning_admin::save_settings(db, id, input)
        .await
        .map_err(translate)
}
pub async fn module(db: &MySqlPool, id: u64) -> Result<ModuleDetails, ServiceError> {
    learning_admin::module(db, id).await.map_err(translate)
}
pub async fn answers(
    db: &MySqlPool,
    id: u64,
    page: Pagination,
) -> Result<Vec<Answer>, ServiceError> {
    learning_admin::answers(db, id, page)
        .await
        .map_err(translate)
}
