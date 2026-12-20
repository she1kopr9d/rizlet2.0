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
        .route("/decks/{id}", get(deck))
        .route("/decks/{id}/cards", post(card))
        .route("/decks/{id}/tags/{slug}", put(deck_tag))
        .route("/learning/users/{id}", get(learner))
        .route("/learning/users/{id}/stats", put(stats))
        .route("/learning/users/{id}/settings", put(settings))
        .route("/learning/modules/{id}", get(module))
        .route("/learning/lessons/{lesson_id}/tasks/{position}/answer", post(answer_diagnostics))
        .route("/learning/sessions/{id}/answers", get(answers))
}

async fn answer_diagnostics(
    State(state):State<AppState>,
    admin:Requires<AdminPanel>,
    Path((lesson_id,position)):Path<(u64,u32)>,
    Json(input):Json<SubmitLessonAnswer>,
)->ApiResult<LearnerTaskDiagnostics>{
    let result=crate::services::learning::submit_lesson_answer(&state,admin.user_id,lesson_id,position,input.response_text,input.elapsed_sec).await?;
    Ok(ApiResponse::ok(LearnerTaskDiagnostics{correct_answer:result.correct_answer,is_correct:result.is_correct,elapsed_sec:result.elapsed_sec,quality:result.quality,weight_used:result.weight_used}))
}

async fn catalog(State(s): State<AppState>, _: Requires<AdminPanel>) -> ApiResult<Catalog> {
    Ok(ApiResponse::ok(service::catalog(&s.db).await?))
}
async fn tag(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<ContentManage>,
    Json(input): Json<TagInput>,
) -> Result<StatusCode, ApiError> {
    service::save_tag(&s.db, input).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn decks(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    page: Pagination,
) -> PaginatedResult<DeckDto> {
    Ok(service::decks(&s.db, page).await?.into())
}
async fn deck(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    Path(id): Path<u64>,
    page: Pagination,
) -> ApiResult<DeckDetails> {
    Ok(ApiResponse::ok(service::deck(&s.db, id, page).await?))
}
async fn create_deck(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    actor: Requires<ContentManage>,
    Json(input): Json<DeckInput>,
) -> Result<(StatusCode, ApiResponse<u64>), ApiError> {
    Ok((
        StatusCode::CREATED,
        ApiResponse::ok(service::create_deck(&s.db, actor.user_id, input).await?),
    ))
}
async fn card(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    actor: Requires<ContentManage>,
    Path(id): Path<u64>,
    Json(input): Json<CardInput>,
) -> Result<StatusCode, ApiError> {
    service::append_card(&s.db, id, actor.user_id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn deck_tag(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<ContentManage>,
    Path((id, slug)): Path<(u64, String)>,
) -> Result<StatusCode, ApiError> {
    service::attach_tag(&s.db, id, slug).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn learner(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    Path(id): Path<u64>,
) -> ApiResult<LearnerDetails> {
    Ok(ApiResponse::ok(service::learner(&s.db, id).await?))
}
async fn stats(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    _: Requires<UsersWrite>,
    Path(id): Path<u64>,
    Json(input): Json<StatsInput>,
) -> ApiResult<UserStatsDto> {
    Ok(ApiResponse::ok(
        service::save_stats(&s.db, id, input).await?,
    ))
}
async fn settings(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    _: Requires<UsersWrite>,
    Path(id): Path<u64>,
    Json(input): Json<SettingsInput>,
) -> ApiResult<LearningSettingsDto> {
    Ok(ApiResponse::ok(
        service::save_settings(&s.db, id, input).await?,
    ))
}
async fn module(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    Path(id): Path<u64>,
) -> ApiResult<ModuleDetails> {
    Ok(ApiResponse::ok(service::module(&s.db, id).await?))
}
async fn answers(
    State(s): State<AppState>,
    _: Requires<AdminPanel>,
    _: Requires<UsersRead>,
    Path(id): Path<u64>,
    page: Pagination,
) -> ApiResult<Vec<AnswerDto>> {
    Ok(ApiResponse::ok(service::answers(&s.db, id, page).await?))
}
