use crate::{
    api::{
        dto::learning::{
            LearnerLesson, LearnerModule, LearnerTaskAnswer, LearningHistory, LessonPreview,
            LessonResult, ModulePreview, StartModuleInput, StartedModule, SubmitLessonAnswer,
        },
        error::ApiError,
        extractors::CurrentUser,
        response::{ApiResponse, ApiResult},
    },
    services::learning as study,
    state::AppState,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct PreviewQuery {
    deck_id: u64,
}

#[derive(Deserialize)]
struct ExamAnswerInput {
    response_text: String,
    elapsed_sec: f64,
}

#[derive(Deserialize)]
struct ReviewAnswerInput {
    response_text: String,
    elapsed_sec: f64,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/modules/preview", get(preview))
        .route("/modules", get(list_modules).post(start))
        .route("/modules/{module_id}", get(module))
        .route("/modules/{module_id}/history", get(history))
        .route("/modules/{module_id}/exam", get(exam_state))
        .route("/modules/{module_id}/exam/start", post(start_exam))
        .route("/review", get(review_queue))
        .route("/review/{block_id}/answer", post(review_answer))
        .route(
            "/modules/{module_id}/exam/tasks/{position}/answer",
            post(answer_exam),
        )
        .route("/lessons/{lesson_id}", get(lesson))
        .route("/lessons/{lesson_id}/preview", get(lesson_preview))
        .route("/lessons/{lesson_id}/complete", post(complete_lesson))
        .route("/lessons/{lesson_id}/tasks/{position}/answer", post(answer))
}

async fn review_queue(
    State(state): State<AppState>,
    user: CurrentUser,
    page: crate::common::pagination::Pagination,
) -> crate::api::response::PaginatedResult<crate::models::learning::ReviewQueueItem> {
    Ok(crate::services::review::due_queue(&state, user.id, page)
        .await?
        .into())
}

async fn review_answer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(block_id): Path<u64>,
    Json(input): Json<ReviewAnswerInput>,
) -> ApiResult<crate::models::learning::ReviewAnswerOutcome> {
    Ok(ApiResponse::ok(
        crate::services::review::answer(
            &state,
            user.id,
            block_id,
            input.response_text,
            input.elapsed_sec,
        )
        .await?,
    ))
}

async fn exam_state(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(module_id): Path<u64>,
) -> ApiResult<crate::models::learning::ExamState> {
    Ok(ApiResponse::ok(
        study::exam_state(&state, user.id, module_id).await?,
    ))
}

async fn start_exam(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(module_id): Path<u64>,
) -> ApiResult<crate::models::learning::ExamAttempt> {
    Ok(ApiResponse::ok(
        study::start_exam(&state, user.id, module_id).await?,
    ))
}

async fn answer_exam(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((module_id, position)): Path<(u64, u32)>,
    Json(input): Json<ExamAnswerInput>,
) -> ApiResult<crate::models::learning::ExamAnswerOutcome> {
    Ok(ApiResponse::ok(
        study::answer_exam(
            &state,
            user.id,
            module_id,
            position,
            input.response_text,
            input.elapsed_sec,
        )
        .await?,
    ))
}

async fn list_modules(
    State(state): State<AppState>,
    user: CurrentUser,
    page: crate::common::pagination::Pagination,
) -> crate::api::response::PaginatedResult<crate::api::dto::learning::ModuleProgress> {
    Ok(study::learner_modules(&state, user.id, page)
        .await?
        .map(Into::into)
        .into())
}

async fn preview(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(query): Query<PreviewQuery>,
) -> ApiResult<ModulePreview> {
    Ok(ApiResponse::ok(
        study::module_preview(&state, user.id, query.deck_id)
            .await?
            .into(),
    ))
}

async fn start(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<StartModuleInput>,
) -> Result<(StatusCode, ApiResponse<StartedModule>), ApiError> {
    Ok((
        StatusCode::CREATED,
        ApiResponse::ok(
            study::start_module(&state, user.id, input.deck_id)
                .await?
                .into(),
        ),
    ))
}

async fn module(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(module_id): Path<u64>,
    page: crate::common::pagination::Pagination,
) -> ApiResult<LearnerModule> {
    Ok(ApiResponse::ok(
        study::learner_module(&state, user.id, module_id, page)
            .await?
            .into(),
    ))
}

async fn history(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(module_id): Path<u64>,
    page: crate::common::pagination::Pagination,
    axum::extract::Query(pages): axum::extract::Query<LearningHistoryPages>,
) -> ApiResult<LearningHistory> {
    Ok(ApiResponse::ok(
        study::module_history(
            &state,
            user.id,
            module_id,
            page.for_list(pages.sessions_page)?,
            page.for_list(pages.exam_attempts_page)?,
        )
        .await?
        .into(),
    ))
}

async fn lesson_preview(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(lesson_id): Path<u64>,
    page: crate::common::pagination::Pagination,
) -> ApiResult<LessonPreview> {
    Ok(ApiResponse::ok(
        study::lesson_preview(&state, user.id, lesson_id, page)
            .await?
            .into(),
    ))
}

async fn lesson(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(lesson_id): Path<u64>,
) -> ApiResult<LearnerLesson> {
    Ok(ApiResponse::ok(
        study::learner_lesson(&state, user.id, lesson_id)
            .await?
            .into(),
    ))
}

async fn answer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((lesson_id, position)): Path<(u64, u32)>,
    Json(input): Json<SubmitLessonAnswer>,
) -> ApiResult<LearnerTaskAnswer> {
    let result = study::submit_lesson_answer(
        &state,
        user.id,
        lesson_id,
        position,
        input.response_text,
        input.choice_id,
        input.elapsed_sec,
    )
    .await?;
    Ok(ApiResponse::ok(LearnerTaskAnswer {
        correct_answer: result.correct_answer,
        is_correct: result.is_correct,
        progress_state: result.progress_state,
    }))
}

#[derive(Deserialize)]
struct CompleteQuery {
    #[serde(default)]
    include_result: bool,
}

async fn complete_lesson(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(lesson_id): Path<u64>,
    Query(query): Query<CompleteQuery>,
) -> Result<Response, ApiError> {
    let result = study::complete_lesson(&state, user.id, lesson_id).await?;
    Ok(if query.include_result {
        ApiResponse::ok(LessonResult::from(result)).into_response()
    } else {
        StatusCode::NO_CONTENT.into_response()
    })
}

#[derive(serde::Deserialize)]
struct LearningHistoryPages {
    sessions_page: Option<u32>,
    exam_attempts_page: Option<u32>,
}
