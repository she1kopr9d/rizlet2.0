use crate::state::AppState;
use crate::{
    common::pagination::{Page, Pagination},
    models::inputs::{CardInput, DeckInput, SettingsInput, StatsInput, TagInput},
    models::{
        content::{Catalog, Deck, DeckDetails},
        learning::{Answer, LearnerDetails, LearningSettings, ModuleDetails, UserStats},
    },
    repositories::{catalog, learning_admin, user_decks},
    services::error::ServiceError,
};
use rust_decimal::Decimal;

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
    Ok(crate::utils::decks::canonical_tag(value)?.0)
}

pub async fn catalog(state: &AppState) -> Result<Catalog, ServiceError> {
    Ok(catalog::catalog(&state.db).await?)
}

pub async fn save_tag(state: &AppState, mut input: TagInput) -> Result<(), ServiceError> {
    input.slug = slug(&input.slug)?;
    input.name = text(input.name, 100)?;
    catalog::save_tag(&state.db, input).await.map_err(translate)
}

pub async fn decks(state: &AppState, page: Pagination) -> Result<Page<Deck>, ServiceError> {
    Ok(catalog::decks(&state.db, page).await?)
}

pub async fn deck(
    state: &AppState,
    id: u64,
    page: Pagination,
) -> Result<DeckDetails, ServiceError> {
    catalog::deck(&state.db, id, page)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn create_deck(state: &AppState, mut input: DeckInput) -> Result<u64, ServiceError> {
    input.source_code = language(&input.source_code)?;
    input.target_code = language(&input.target_code)?;
    input.title = text(input.title, 255)?;
    catalog::create_deck(&state.db, input)
        .await
        .map_err(translate)
}

pub async fn delete_deck(state: &AppState, id: u64) -> Result<(), ServiceError> {
    user_decks::delete_deck_as_admin(&state.db, id)
        .await
        .map_err(translate)
}

pub async fn append_card(
    state: &AppState,
    id: u64,
    actor: u64,
    mut input: CardInput,
) -> Result<(), ServiceError> {
    input.term = text(input.term, 2000)?;
    input.translation = text(input.translation, 2000)?;
    catalog::append_card(&state.db, id, actor, input)
        .await
        .map_err(translate)
}

pub async fn attach_tag(state: &AppState, id: u64, value: String) -> Result<(), ServiceError> {
    catalog::attach_tag(&state.db, id, &slug(&value)?)
        .await
        .map_err(translate)
}

pub async fn learner(
    state: &AppState,
    id: u64,
    modules_page: crate::common::pagination::Pagination,
    sessions_page: crate::common::pagination::Pagination,
    progress_page: crate::common::pagination::Pagination,
) -> Result<LearnerDetails, ServiceError> {
    learning_admin::learner(&state.db, id, modules_page, sessions_page, progress_page)
        .await
        .map_err(translate)
}

pub async fn save_stats(
    state: &AppState,
    id: u64,
    input: StatsInput,
) -> Result<UserStats, ServiceError> {
    if input.exam_streak > input.max_exam_streak
        || input.day_streak > input.max_day_streak
        || input.skips_left > crate::utils::streaks::MONTHLY_SKIPS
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
    learning_admin::save_stats(&state.db, id, input)
        .await
        .map_err(translate)
}

pub async fn save_settings(
    state: &AppState,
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
    learning_admin::save_settings(&state.db, id, input)
        .await
        .map_err(translate)
}

pub async fn module(
    state: &AppState,
    id: u64,
    page: crate::common::pagination::Pagination,
) -> Result<ModuleDetails, ServiceError> {
    learning_admin::module(&state.db, id, page)
        .await
        .map_err(translate)
}

pub async fn answers(
    state: &AppState,
    id: u64,
    page: Pagination,
) -> Result<Page<Answer>, ServiceError> {
    learning_admin::answers(&state.db, id, page)
        .await
        .map_err(translate)
}
