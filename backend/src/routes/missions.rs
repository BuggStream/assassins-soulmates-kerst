use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use sqlx::SqliteConnection;

use super::require_setup;
use crate::{
    AppState,
    auth::Viewer,
    error::{ApiError, ApiResult},
    input,
    visibility::find_visible_mission,
};

const MAX_MISSIONS: i64 = 1000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionBody {
    text: String,
    /// `None` puts the mission in the general pool.
    target_id: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionUpdate {
    text: String,
    target_id: Option<i64>,
    /// The mission as the moderator saw it, so that nobody overwrites a newer
    /// edit without knowing.
    seen: MissionBody,
}

/// Checks that the target is someone else in this game, and returns whether
/// they are a moderator.
async fn check_target(
    db: &mut SqliteConnection,
    viewer: &Viewer,
    target_id: i64,
) -> ApiResult<bool> {
    if target_id == viewer.id {
        return Err(ApiError::invalid("mission_about_self"));
    }
    sqlx::query_scalar("SELECT is_moderator FROM players WHERE id = ? AND game_id = ?")
        .bind(target_id)
        .bind(viewer.game_id)
        .fetch_optional(db)
        .await?
        .ok_or(ApiError::invalid("unknown_target"))
}

pub async fn create(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<MissionBody>,
) -> ApiResult<StatusCode> {
    let text = input::mission_text(&body.text)?;

    let mut tx = state.db.begin().await?;
    require_setup(&mut tx, viewer.game_id).await?;
    if let Some(target_id) = body.target_id {
        check_target(&mut tx, &viewer, target_id).await?;
    }
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM missions WHERE game_id = ?")
        .bind(viewer.game_id)
        .fetch_one(&mut *tx)
        .await?;
    if count >= MAX_MISSIONS {
        return Err(ApiError::conflict("too_many_missions"));
    }
    sqlx::query("INSERT INTO missions (game_id, text, target_id, created_by) VALUES (?, ?, ?, ?)")
        .bind(viewer.game_id)
        .bind(text)
        .bind(body.target_id)
        .bind(viewer.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
    Json(body): Json<MissionUpdate>,
) -> ApiResult<StatusCode> {
    let text = input::mission_text(&body.text)?;

    let mut tx = state.db.begin().await?;
    require_setup(&mut tx, viewer.game_id).await?;
    let current_target = find_visible_mission(&mut tx, &viewer, id).await?;
    if let Some(target_id) = body.target_id.filter(|new| Some(*new) != current_target) {
        // Moderators could already read this mission, so it can never become a
        // secret one about them. It has to be written anew.
        if check_target(&mut tx, &viewer, target_id).await? {
            return Err(ApiError::conflict("moderator_saw_mission"));
        }
    }
    let updated = sqlx::query(
        "UPDATE missions SET text = ?, target_id = ?
         WHERE id = ? AND text = ? AND target_id IS ?",
    )
    .bind(text)
    .bind(body.target_id)
    .bind(id)
    .bind(body.seen.text)
    .bind(body.seen.target_id)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::conflict("mission_changed"));
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Takes the mission as the moderator saw it, like [`MissionUpdate::seen`].
pub async fn delete(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
    Json(seen): Json<MissionBody>,
) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    require_setup(&mut tx, viewer.game_id).await?;
    find_visible_mission(&mut tx, &viewer, id).await?;
    let deleted = sqlx::query("DELETE FROM missions WHERE id = ? AND text = ? AND target_id IS ?")
        .bind(id)
        .bind(seen.text)
        .bind(seen.target_id)
        .execute(&mut *tx)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(ApiError::conflict("mission_changed"));
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
