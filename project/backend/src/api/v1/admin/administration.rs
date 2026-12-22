use crate::{
    api::{
        dto::{administration::*, content::DeckDto, learning::*},
        error::ApiError,
        extractors::Requires,
        response::{ApiResponse, ApiResult, PaginatedResult},
    },
    common::pagination::Pagination,
    rbac::permissions::{AdminPanel, ContentManage, UsersRead, UsersWrite},
    services::administration as service,
    state::AppState,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, put},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/catalog", get(catalog))
        .route("/catalog/tags", put(tag))
        .route("/decks", get(decks).post(create_deck))
        .route("/decks/{id}", get(deck).delete(delete_deck))
        .route("/decks/{id}/cards", post(card))
        .route("/decks/{id}/tags/{slug}", put(deck_tag))
        .route("/learning/users/{id}", get(learner))
        .route("/learning/users/{id}/stats", put(stats))
        .route("/learning/users/{id}/settings", put(settings))
        .route("/learning/modules/{id}", get(module))
        .route(
            "/learning/lessons/{lesson_id}/tasks/{position}/answer",
            post(answer_diagnostics),
        )
        .route("/learning/sessions/{id}/answers", get(answers))
}

async fn answer_diagnostics(
    State(state): State<AppState>,
    admin: Requires<AdminPanel>,
    Path((lesson_id, position)): Path<(u64, u32)>,
    Json(input): Json<SubmitLessonAnswer>,
) -> ApiResult<LearnerTaskDiagnostics> {
    let result = crate::services::learning::submit_lesson_answer(
        &state,
        admin.user_id,
        lesson_id,
        position,
        input.response_text,
        input.choice_id,
        input.elapsed_sec,
    )
    .await?;
    Ok(ApiResponse::ok(LearnerTaskDiagnostics {
        correct_answer: result.correct_answer,
        is_correct: result.is_correct,
        elapsed_sec: result.elapsed_sec,
        quality: result.quality,
        weight_used: result.weight_used,
        progress_state: result.progress_state,
    }))
}

async fn catalog(State(state): State<AppState>, _: Requires<AdminPanel>) -> ApiResult<Catalog> {
    Ok(ApiResponse::ok(service::catalog(&state).await?.into()))
}

async fn tag(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<ContentManage>,
    Json(input): Json<TagInput>,
) -> Result<StatusCode, ApiError> {
    service::save_tag(&state, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn decks(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    page: Pagination,
) -> PaginatedResult<DeckDto> {
    Ok(service::decks(&state, page).await?.map(Into::into).into())
}

async fn deck(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    Path(id): Path<u64>,
    page: Pagination,
) -> ApiResult<DeckDetails> {
    Ok(ApiResponse::ok(
        service::deck(&state, id, page).await?.into(),
    ))
}

async fn delete_deck(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<ContentManage>,
    Path(id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    service::delete_deck(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_deck(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<ContentManage>,
    Json(input): Json<DeckInput>,
) -> Result<(StatusCode, ApiResponse<u64>), ApiError> {
    Ok((
        StatusCode::CREATED,
        ApiResponse::ok(service::create_deck(&state, input).await?),
    ))
}

async fn card(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    actor: Requires<ContentManage>,
    Path(id): Path<u64>,
    Json(input): Json<CardInput>,
) -> Result<StatusCode, ApiError> {
    service::append_card(&state, id, actor.user_id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn deck_tag(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<ContentManage>,
    Path((id, slug)): Path<(u64, String)>,
) -> Result<StatusCode, ApiError> {
    service::attach_tag(&state, id, slug).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn learner(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    Path(id): Path<u64>,
    page: crate::common::pagination::Pagination,
    axum::extract::Query(pages): axum::extract::Query<LearnerDetailsPages>,
) -> ApiResult<LearnerDetails> {
    Ok(ApiResponse::ok(
        service::learner(
            &state,
            id,
            page.for_list(pages.modules_page)?,
            page.for_list(pages.sessions_page)?,
            page.for_list(pages.progress_page)?,
        )
        .await?
        .into(),
    ))
}

async fn stats(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    _: Requires<UsersWrite>,
    Path(id): Path<u64>,
    Json(input): Json<StatsInput>,
) -> ApiResult<UserStatsDto> {
    Ok(ApiResponse::ok(
        service::save_stats(&state, id, input).await?.into(),
    ))
}

async fn settings(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    _: Requires<UsersWrite>,
    Path(id): Path<u64>,
    Json(input): Json<SettingsInput>,
) -> ApiResult<LearningSettingsDto> {
    Ok(ApiResponse::ok(
        service::save_settings(&state, id, input).await?.into(),
    ))
}

async fn module(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    Path(id): Path<u64>,
    page: crate::common::pagination::Pagination,
) -> ApiResult<ModuleDetails> {
    Ok(ApiResponse::ok(
        service::module(&state, id, page).await?.into(),
    ))
}

async fn answers(
    State(state): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    Path(id): Path<u64>,
    page: Pagination,
) -> PaginatedResult<AnswerDto> {
    Ok(service::answers(&state, id, page)
        .await?
        .map(Into::into)
        .into())
}

#[derive(serde::Deserialize)]
struct LearnerDetailsPages {
    modules_page: Option<u32>,
    sessions_page: Option<u32>,
    progress_page: Option<u32>,
}
