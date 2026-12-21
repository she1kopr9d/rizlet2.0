use crate::{
    api::dto::administration::{CatalogFilter, UserCardInput, UserDeckInput, UserDeckUpdate},
    common::pagination::{Page, Pagination},
    models::content::{Catalog, UserDeckDetails, UserDeckSummary},
    repositories::user_decks,
    services::error::ServiceError,
    state::AppState,
};
use std::{collections::BTreeMap, future::Future};

fn map_db_error(error: sqlx::Error) -> ServiceError {
    match error {
        sqlx::Error::RowNotFound => ServiceError::NotFound,
        sqlx::Error::Database(ref database) if database.is_foreign_key_violation() => {
            ServiceError::Validation("Выбранный язык или тег не найден".into())
        }
        sqlx::Error::Database(ref database) if database.is_unique_violation() => {
            ServiceError::Conflict("Такая запись уже существует")
        }
        error => error.into(),
    }
}

fn validate_text(value: String, max: usize) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max {
        Err(ServiceError::Validation(format!(
            "Поле должно содержать от 1 до {max} символов"
        )))
    } else {
        Ok(value.into())
    }
}

fn language(value: String) -> Result<String, ServiceError> {
    let value = value.trim().to_ascii_lowercase();
    if value.len() != 2 || !value.bytes().all(|b| b.is_ascii_lowercase()) {
        Err(ServiceError::Validation("Укажите язык из списка".into()))
    } else {
        Ok(value)
    }
}

pub fn canonical_tag(raw: &str) -> Result<(String, String), ServiceError> {
    let display = raw.trim().trim_start_matches('#').trim();
    if display.is_empty() || display.chars().count() > 80 {
        return Err(ServiceError::Validation(
            "Хэштег должен содержать от 1 до 80 символов".into(),
        ));
    }
    let mut slug = String::new();
    let mut separator = false;
    for ch in display.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            slug.push(ch);
            separator = false;
        } else if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !slug.is_empty() && !separator {
                slug.push('-');
                separator = true;
            }
        } else if !slug.is_empty() && !separator {
            slug.push('-');
            separator = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() || slug.len() > 80 {
        return Err(ServiceError::Validation(
            "Некорректная длина хэштега".into(),
        ));
    }
    Ok((slug, display.to_string()))
}

fn validate_deck(
    mut input: UserDeckInput,
) -> Result<(UserDeckInput, Vec<(String, String)>), ServiceError> {
    input.title = validate_text(input.title, 255)?;
    input.source_code = language(input.source_code)?;
    input.target_code = language(input.target_code)?;
    if input.source_code == input.target_code {
        return Err(ServiceError::Validation("Выберите разные языки".into()));
    }
    let mut tags = BTreeMap::new();
    for value in &input.tags {
        let (slug, name) = canonical_tag(value)?;
        tags.entry(slug).or_insert(name);
    }
    for card in &mut input.cards {
        card.term = validate_text(std::mem::take(&mut card.term), 2000)?;
        card.translation = validate_text(std::mem::take(&mut card.translation), 2000)?;
    }
    if input.cards.len() > 500 {
        return Err(ServiceError::Validation(
            "В одном запросе можно сохранить не более 500 карточек".into(),
        ));
    }
    input.tags.clear();
    Ok((input, tags.into_iter().collect()))
}

pub trait Command {
    type Output;
    fn execute(
        self,
        state: &AppState,
    ) -> impl Future<Output = Result<Self::Output, ServiceError>> + Send;
}

pub async fn dispatch<C: Command>(state: &AppState, command: C) -> Result<C::Output, ServiceError> {
    command.execute(state).await
}

pub struct SaveDeck {
    pub owner_id: u64,
    pub input: UserDeckInput,
}
impl Command for SaveDeck {
    type Output = u64;
    async fn execute(self, state: &AppState) -> Result<u64, ServiceError> {
        let (input, tags) = validate_deck(self.input)?;
        let cards = input
            .cards
            .iter()
            .map(|card| (card.term.clone(), card.translation.clone()))
            .collect();
        user_decks::create(&state.db, self.owner_id, input, tags, cards)
            .await
            .map_err(map_db_error)
    }
}

pub struct UpdateDeck {
    pub owner_id: u64,
    pub deck_id: u64,
    pub input: UserDeckUpdate,
}
impl Command for UpdateDeck {
    type Output = ();
    async fn execute(self, state: &AppState) -> Result<(), ServiceError> {
        let title = validate_text(self.input.title, 255)?;
        let source = language(self.input.source_code)?;
        let target = language(self.input.target_code)?;
        if source == target {
            return Err(ServiceError::Validation("Выберите разные языки".into()));
        }
        user_decks::update_metadata(
            &state.db,
            self.owner_id,
            self.deck_id,
            title,
            source,
            target,
            self.input.is_public,
        )
        .await
        .map_err(map_db_error)
    }
}

pub async fn add_tag(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
    value: String,
) -> Result<(), ServiceError> {
    let tag = canonical_tag(&value)?;
    user_decks::add_tag(&state.db, user_id, deck_id, tag)
        .await
        .map_err(map_db_error)
}

pub async fn remove_tag(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
    value: String,
) -> Result<(), ServiceError> {
    let (slug, _) = canonical_tag(&value)?;
    user_decks::remove_tag(&state.db, user_id, deck_id, &slug)
        .await
        .map_err(map_db_error)
}

pub async fn mine(
    state: &AppState,
    user_id: u64,
    pagination: Pagination,
) -> Result<Page<UserDeckSummary>, ServiceError> {
    Ok(user_decks::my_decks(&state.db, user_id, pagination).await?)
}

pub async fn browse(
    state: &AppState,
    user_id: u64,
    pagination: Pagination,
    filter: &CatalogFilter,
) -> Result<Page<UserDeckSummary>, ServiceError> {
    if filter.q.as_deref().unwrap_or("").chars().count() > 100 {
        return Err(ServiceError::Validation(
            "Запрос поиска длиннее 100 символов".into(),
        ));
    }
    Ok(user_decks::browse(&state.db, user_id, pagination, filter).await?)
}

pub async fn catalog(state: &AppState) -> Result<Catalog, ServiceError> {
    Ok(crate::repositories::catalog::catalog(&state.db).await?)
}

pub async fn create(
    state: &AppState,
    user_id: u64,
    input: UserDeckInput,
) -> Result<u64, ServiceError> {
    dispatch(
        state,
        SaveDeck {
            owner_id: user_id,
            input,
        },
    )
    .await
}

pub async fn update(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
    input: UserDeckUpdate,
) -> Result<(), ServiceError> {
    dispatch(
        state,
        UpdateDeck {
            owner_id: user_id,
            deck_id,
            input,
        },
    )
    .await
}

pub async fn fork(state: &AppState, user_id: u64, deck_id: u64) -> Result<u64, ServiceError> {
    user_decks::fork(&state.db, user_id, deck_id)
        .await
        .map_err(map_db_error)
}

pub async fn detail(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
) -> Result<UserDeckDetails, ServiceError> {
    user_decks::detail(&state.db, user_id, deck_id)
        .await
        .map_err(map_db_error)
}

pub async fn subscribe(state: &AppState, user_id: u64, deck_id: u64) -> Result<(), ServiceError> {
    user_decks::subscribe(&state.db, user_id, deck_id)
        .await
        .map_err(map_db_error)
}

pub async fn unsubscribe(state: &AppState, user_id: u64, deck_id: u64) -> Result<(), ServiceError> {
    user_decks::unsubscribe(&state.db, user_id, deck_id).await?;
    Ok(())
}

pub async fn add_card(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
    input: UserCardInput,
) -> Result<(), ServiceError> {
    user_decks::append_card(
        &state.db,
        user_id,
        deck_id,
        validate_text(input.term, 2000)?,
        validate_text(input.translation, 2000)?,
    )
    .await
    .map_err(map_db_error)
}

pub async fn import_cards(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
    cards: Vec<UserCardInput>,
) -> Result<usize, ServiceError> {
    if cards.is_empty() {
        return Err(ServiceError::Validation(
            "Добавьте хотя бы одну карточку для импорта".into(),
        ));
    }
    if cards.len() > 500 {
        return Err(ServiceError::Validation(
            "За один раз можно импортировать не более 500 карточек".into(),
        ));
    }
    let cards = cards
        .into_iter()
        .map(|card| {
            Ok((
                validate_text(card.term, 2000)?,
                validate_text(card.translation, 2000)?,
            ))
        })
        .collect::<Result<Vec<_>, ServiceError>>()?;
    user_decks::append_cards(&state.db, user_id, deck_id, cards)
        .await
        .map_err(map_db_error)
}

pub async fn delete_card(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
    card_id: u64,
) -> Result<(), ServiceError> {
    user_decks::delete_card(&state.db, user_id, deck_id, card_id)
        .await
        .map_err(map_db_error)
}

pub async fn delete_deck(
    state: &AppState,
    user_id: u64,
    deck_id: u64,
) -> Result<(), ServiceError> {
    user_decks::delete_owned_deck(&state.db, user_id, deck_id)
        .await
        .map_err(map_db_error)
}
