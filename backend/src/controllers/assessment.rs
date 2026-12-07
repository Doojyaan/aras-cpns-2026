use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
};
use loco_rs::{app::AppContext, controller::Routes};
use serde::Deserialize;

use crate::{
    error::ApiError,
    services::{
        assessment::{
            AttemptResultDto, AttemptStateDto, AttemptSummaryDto, BookmarkItemDto,
            PackageSummaryDto, SaveAnswerInput, SaveAnswerResponseDto, StartAttemptInput,
            finish_attempt, get_attempt_result, get_attempt_state, list_attempts, list_bookmarks,
            list_packages, remove_bookmark, save_answer, start_attempt, upsert_bookmark,
        },
        auth::AuthUser,
    },
};

#[derive(Debug, Deserialize)]
struct BookmarkPayload {
    #[serde(default)]
    note: String,
}

async fn get_packages(
    State(ctx): State<AppContext>,
    AuthUser(_user): AuthUser,
) -> Result<Json<Vec<PackageSummaryDto>>, ApiError> {
    Ok(Json(list_packages(&ctx.db).await?))
}

async fn create_attempt(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Json(payload): Json<StartAttemptInput>,
) -> Result<(StatusCode, Json<AttemptStateDto>), ApiError> {
    let state = start_attempt(&ctx.db, &user, payload).await?;
    Ok((StatusCode::CREATED, Json(state)))
}

async fn get_attempts(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
) -> Result<Json<Vec<AttemptSummaryDto>>, ApiError> {
    Ok(Json(list_attempts(&ctx.db, &user.id).await?))
}

async fn get_attempt(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<AttemptStateDto>, ApiError> {
    Ok(Json(get_attempt_state(&ctx.db, &id, &user.id).await?))
}

async fn put_answer(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path((id, position)): Path<(String, i32)>,
    Json(payload): Json<SaveAnswerInput>,
) -> Result<Json<SaveAnswerResponseDto>, ApiError> {
    Ok(Json(
        save_answer(&ctx.db, &id, &user.id, position, payload).await?,
    ))
}

async fn post_finish(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<AttemptResultDto>, ApiError> {
    Ok(Json(finish_attempt(&ctx.db, &id, &user.id).await?))
}

async fn get_result(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<AttemptResultDto>, ApiError> {
    Ok(Json(get_attempt_result(&ctx.db, &id, &user.id).await?))
}

async fn get_bookmarks(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
) -> Result<Json<Vec<BookmarkItemDto>>, ApiError> {
    Ok(Json(list_bookmarks(&ctx.db, &user.id).await?))
}

async fn put_bookmark(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(question_id): Path<String>,
    Json(payload): Json<BookmarkPayload>,
) -> Result<Json<serde_json::Value>, ApiError> {
    upsert_bookmark(&ctx.db, &user.id, &question_id, &payload.note).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn delete_bookmark(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(question_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    remove_bookmark(&ctx.db, &user.id, &question_id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/skd")
        .add("/packages", get(get_packages))
        .add("/attempts", get(get_attempts))
        .add("/attempts", post(create_attempt))
        .add("/attempts/{id}", get(get_attempt))
        .add("/attempts/{id}/answers/{position}", put(put_answer))
        .add("/attempts/{id}/finish", post(post_finish))
        .add("/attempts/{id}/result", get(get_result))
        .add("/bookmarks", get(get_bookmarks))
        .add("/bookmarks/{question_id}", put(put_bookmark))
        .add("/bookmarks/{question_id}", delete(delete_bookmark))
}
