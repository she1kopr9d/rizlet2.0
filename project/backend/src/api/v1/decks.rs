use crate::{
    api::dto::administration::{
        Catalog, CatalogFilter, UserCardInput, UserCardsInput, UserDeckDetails, UserDeckInput,
        UserDeckSummary, UserDeckUpdate, UserTagInput, WordRow,
    },
    api::{
        error::ApiError,
        extractors::CurrentUser,
        response::{ApiResponse, ApiResult, PaginatedResult},
    },
    common::pagination::Pagination,
    services::decks,
    state::AppState,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post, put},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/words", get(words))
        .route("/catalog", get(catalog))
        .route("/browse", get(browse))
        .route("/mine", get(mine).post(create))
        .route("/{id}", get(detail).put(update).delete(remove_deck))
        .route("/{id}/undo", post(undo))
        .route("/{id}/fork", post(fork))
        .route("/{id}/subscription", post(subscribe).delete(unsubscribe))
        .route("/{id}/cards", post(card))
        .route("/{id}/cards/import", post(import_cards))
        .route("/{id}/cards/{card}", delete(remove_card))
        .route("/{id}/tags", put(add_tag))
        .route("/{id}/tags/{tag}", delete(remove_tag))
}

async fn catalog(State(state): State<AppState>, _: CurrentUser) -> ApiResult<Catalog> {
    Ok(ApiResponse::ok(decks::catalog(&state).await?.into()))
}

async fn mine(
    State(state): State<AppState>,
    user: CurrentUser,
    pagination: Pagination,
    Query(options): Query<MineOptions>,
) -> PaginatedResult<UserDeckSummary> {
    Ok(decks::mine(&state, user.id, pagination, options.available)
        .await?
        .map(Into::into)
        .into())
}

async fn browse(
    State(state): State<AppState>,
    user: CurrentUser,
    pagination: Pagination,
    Query(filter): Query<CatalogFilter>,
) -> PaginatedResult<UserDeckSummary> {
    Ok(decks::browse(&state, user.id, pagination, &filter)
        .await?
        .map(Into::into)
        .into())
}

async fn create(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<UserDeckInput>,
) -> Result<(StatusCode, ApiResponse<u64>), ApiError> {
    Ok((
        StatusCode::CREATED,
        ApiResponse::ok(decks::create(&state, user.id, input).await?),
    ))
}

async fn detail(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
    page: crate::common::pagination::Pagination,
) -> ApiResult<UserDeckDetails> {
    Ok(ApiResponse::ok(
        decks::detail(&state, user.id, deck_id, page).await?.into(),
    ))
}

async fn update(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
    Json(input): Json<UserDeckUpdate>,
) -> Result<StatusCode, ApiError> {
    decks::update(&state, user.id, deck_id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_deck(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    decks::delete_deck(&state, user.id, deck_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn fork(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
) -> Result<(StatusCode, ApiResponse<u64>), ApiError> {
    Ok((
        StatusCode::CREATED,
        ApiResponse::ok(decks::fork(&state, user.id, deck_id).await?),
    ))
}

async fn subscribe(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    decks::subscribe(&state, user.id, deck_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn unsubscribe(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    decks::unsubscribe(&state, user.id, deck_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn card(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
    Json(input): Json<UserCardInput>,
) -> Result<StatusCode, ApiError> {
    decks::add_card(&state, user.id, deck_id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn import_cards(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
    Json(input): Json<UserCardsInput>,
) -> ApiResult<usize> {
    Ok(ApiResponse::ok(
        decks::import_cards(&state, user.id, deck_id, input.cards).await?,
    ))
}

async fn remove_card(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((deck_id, card_id)): Path<(u64, u64)>,
) -> Result<StatusCode, ApiError> {
    decks::delete_card(&state, user.id, deck_id, card_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_tag(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
    Json(input): Json<UserTagInput>,
) -> Result<StatusCode, ApiError> {
    decks::add_tag(&state, user.id, deck_id, input.tag).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_tag(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((deck_id, tag)): Path<(u64, String)>,
) -> Result<StatusCode, ApiError> {
    decks::remove_tag(&state, user.id, deck_id, tag).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Deserialize)]
struct MineOptions {
    #[serde(default)]
    available: bool,
}
async fn words(
    State(state): State<AppState>,
    user: CurrentUser,
    page: Pagination,
    Query(filter): Query<CatalogFilter>,
) -> PaginatedResult<WordRow> {
    Ok(decks::words(&state, user.id, page, &filter)
        .await?
        .map(Into::into)
        .into())
}

async fn undo(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(deck_id): Path<u64>,
    Json(action): Json<crate::models::content::DeckUndo>,
) -> Result<StatusCode, ApiError> {
    decks::undo(&state, user.id, deck_id, action).await?;
    Ok(StatusCode::NO_CONTENT)
}
