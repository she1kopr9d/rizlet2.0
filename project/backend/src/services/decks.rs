use crate::utils::decks::{canonical_tag, language, validate_deck, validate_text};
use crate::{
    common::pagination::{Page, Pagination},
    models::content::{Catalog, DeckCommandKind, DeckUndo, UserDeckDetails, UserDeckSummary},
    models::inputs::{CatalogFilter, UserCardInput, UserDeckInput, UserDeckUpdate},
    repositories::user_decks,
    services::error::ServiceError,
    state::AppState,
};
use std::future::Future;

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

pub trait Command {
    const KIND: DeckCommandKind;

    async fn undo(
        state: &AppState,
        owner: u64,
        deck_id: u64,
        id: String,
    ) -> Result<(), ServiceError> {
        let expected = DeckUndo {
            id,
            kind: Self::KIND,
        };
        let undone = crate::repositories::deck_undo::undo(&state.db, deck_id, owner, expected)
            .await
            .map_err(map_db_error)?;
        if !undone {
            return Err(ServiceError::Conflict(
                "Отмена недоступна. Словарь уже изменился или используется. Обновите страницу.",
            ));
        }
        Ok(())
    }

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
    const KIND: DeckCommandKind = DeckCommandKind::Create;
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
    const KIND: DeckCommandKind = DeckCommandKind::Update;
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
    available: bool,
) -> Result<Page<UserDeckSummary>, ServiceError> {
    Ok(user_decks::my_decks(&state.db, user_id, pagination, available).await?)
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
    page: crate::common::pagination::Pagination,
) -> Result<UserDeckDetails, ServiceError> {
    user_decks::detail(&state.db, user_id, deck_id, page)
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

pub async fn delete_deck(state: &AppState, user_id: u64, deck_id: u64) -> Result<(), ServiceError> {
    user_decks::delete_owned_deck(&state.db, user_id, deck_id)
        .await
        .map_err(map_db_error)
}

pub async fn words(
    state: &AppState,
    id: u64,
    page: Pagination,
    filter: &CatalogFilter,
) -> Result<Page<crate::models::content::WordRow>, ServiceError> {
    Ok(user_decks::words(&state.db, id, page, filter).await?)
}

pub async fn undo(
    state: &AppState,
    owner: u64,
    deck_id: u64,
    action: DeckUndo,
) -> Result<(), ServiceError> {
    match action.kind {
        DeckCommandKind::Create => SaveDeck::undo(state, owner, deck_id, action.id).await,
        DeckCommandKind::Update => UpdateDeck::undo(state, owner, deck_id, action.id).await,
    }
}
