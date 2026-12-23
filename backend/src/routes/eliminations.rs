use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;

use super::require_started;
use crate::{
    AppState,
    auth::Viewer,
    error::{ApiError, ApiResult},
    progress::Progress,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewElimination {
    victim_id: i64,
    /// `None` when the player stopped without being killed.
    killer_id: Option<i64>,
}

pub async fn create(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<NewElimination>,
) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;
    let progress = Progress::load(&mut tx, viewer.game_id).await?;
    if progress.ended {
        return Err(ApiError::conflict("game_ended"));
    }

    let mut involved = [Some(body.victim_id), body.killer_id].into_iter().flatten();
    if !involved.all(|id| progress.contains(id)) {
        return Err(ApiError::invalid("unknown_player"));
    }
    if progress.is_out(body.victim_id) {
        return Err(ApiError::conflict("already_out"));
    }
    progress.require_unfinished()?;
    // Only whoever held the card about the victim can have killed them. The
    // killer may be out by now, when this kill is reported late.
    if !progress.allows(body.victim_id, body.killer_id) {
        return Err(ApiError::conflict("wrong_killer"));
    }

    sqlx::query(
        "INSERT INTO eliminations (game_id, victim_id, killer_id, reported_by)
         VALUES (?, ?, ?, ?)",
    )
    .bind(viewer.game_id)
    .bind(body.victim_id)
    .bind(body.killer_id)
    .bind(viewer.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Undoes the most recent report. Older ones are fixed, because later reports
/// were checked against them.
pub async fn delete(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(victim_id): Path<i64>,
) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;
    let progress = Progress::load(&mut tx, viewer.game_id).await?;

    if progress.ended {
        return Err(ApiError::conflict("game_ended"));
    }
    if !progress.is_out(victim_id) {
        return Err(ApiError::NOT_FOUND);
    }
    if progress.eliminations.last().map(|e| e.victim_id) != Some(victim_id) {
        return Err(ApiError::conflict("not_latest"));
    }
    sqlx::query("DELETE FROM eliminations WHERE game_id = ? AND victim_id = ?")
        .bind(viewer.game_id)
        .bind(victim_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
