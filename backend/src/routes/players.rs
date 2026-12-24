use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;

use super::require_players_unlocked;
use crate::{
    AppState,
    auth::{Viewer, new_token},
    error::{ApiError, ApiResult},
    input,
};

const MAX_PLAYERS: usize = 200;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPlayer {
    name: String,
    #[serde(default)]
    is_moderator: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerChange {
    name: Option<String>,
    is_moderator: Option<bool>,
}

/// Cards show only a name, so names must be unique within a game.
async fn require_free_name(
    db: &mut SqliteConnection,
    game_id: i64,
    name: &str,
    except: Option<i64>,
) -> ApiResult<()> {
    let players: Vec<(i64, String)> =
        sqlx::query_as("SELECT id, name FROM players WHERE game_id = ?")
            .bind(game_id)
            .fetch_all(db)
            .await?;
    // Compared here because SQLite only ignores case for ASCII letters.
    let wanted = name.to_lowercase();
    if players
        .iter()
        .any(|(id, name)| Some(*id) != except && name.to_lowercase() == wanted)
    {
        return Err(ApiError::conflict("name_taken"));
    }
    if except.is_none() && players.len() >= MAX_PLAYERS {
        return Err(ApiError::conflict("too_many_players"));
    }
    Ok(())
}

pub async fn create(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<NewPlayer>,
) -> ApiResult<StatusCode> {
    if body.is_moderator {
        viewer.require_organiser()?;
    }
    let name = input::player_name(&body.name)?;

    let mut tx = state.db.begin().await?;
    require_players_unlocked(&mut tx, viewer.game_id).await?;
    require_free_name(&mut tx, viewer.game_id, &name, None).await?;
    sqlx::query("INSERT INTO players (game_id, name, is_moderator, token) VALUES (?, ?, ?, ?)")
        .bind(viewer.game_id)
        .bind(name)
        .bind(body.is_moderator)
        .bind(body.is_moderator.then(new_token))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
pub struct Import {
    names: Vec<String>,
}

#[derive(Serialize)]
pub struct Imported {
    added: usize,
    /// Names that were already taken, each reported once.
    skipped: Vec<String>,
}

/// Adds many players at once. Blank entries are ignored.
pub async fn import(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<Import>,
) -> ApiResult<Json<Imported>> {
    let mut tx = state.db.begin().await?;
    require_players_unlocked(&mut tx, viewer.game_id).await?;
    let existing: Vec<String> = sqlx::query_scalar("SELECT name FROM players WHERE game_id = ?")
        .bind(viewer.game_id)
        .fetch_all(&mut *tx)
        .await?;
    let mut taken: HashSet<String> = existing.iter().map(|name| name.to_lowercase()).collect();

    let mut added = 0;
    let mut skipped: Vec<String> = Vec::new();
    let mut reported = HashSet::new();
    for raw in &body.names {
        let name = match input::player_name(raw) {
            Ok(name) => name,
            Err(ApiError::Client(_, "name_empty")) => continue,
            Err(error) => return Err(error),
        };
        let key = name.to_lowercase();
        if !taken.insert(key.clone()) {
            if reported.insert(key) {
                skipped.push(name);
            }
            continue;
        }
        if taken.len() > MAX_PLAYERS {
            return Err(ApiError::conflict("too_many_players"));
        }
        sqlx::query("INSERT INTO players (game_id, name) VALUES (?, ?)")
            .bind(viewer.game_id)
            .bind(name)
            .execute(&mut *tx)
            .await?;
        added += 1;
    }
    tx.commit().await?;
    Ok(Json(Imported { added, skipped }))
}

/// Renames a player, or gives or takes the moderator role. Taking it revokes
/// the link; giving it again creates a new one. The role is up to the organiser.
pub async fn update(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
    Json(body): Json<PlayerChange>,
) -> ApiResult<StatusCode> {
    if body.is_moderator.is_some() {
        viewer.require_organiser()?;
    }

    let mut tx = state.db.begin().await?;
    require_players_unlocked(&mut tx, viewer.game_id).await?;
    let (was_moderator, is_organiser) = find_editable(&mut tx, &viewer, id).await?;

    if let Some(name) = body.name {
        let name = input::player_name(&name)?;
        require_free_name(&mut tx, viewer.game_id, &name, Some(id)).await?;
        sqlx::query("UPDATE players SET name = ? WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(is_moderator) = body.is_moderator.filter(|new| *new != was_moderator) {
        if is_organiser {
            return Err(ApiError::conflict("organiser_is_fixed"));
        }
        // Only a moderator can help with Soulmates, and a new one doesn't yet.
        sqlx::query(
            "UPDATE players SET is_moderator = ?, token = ?, helps_soulmates = 0 WHERE id = ?",
        )
        .bind(is_moderator)
        .bind(is_moderator.then(new_token))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes a player together with the missions about them.
pub async fn delete(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    require_players_unlocked(&mut tx, viewer.game_id).await?;
    let (_, is_organiser) = find_editable(&mut tx, &viewer, id).await?;
    if is_organiser {
        return Err(ApiError::conflict("organiser_is_fixed"));
    }
    sqlx::query("DELETE FROM players WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Finds a player the viewer may rename or remove. Only the organiser may do
/// that to moderators. Returns whether the player is a moderator and whether
/// they are the organiser.
async fn find_editable(
    db: &mut SqliteConnection,
    viewer: &Viewer,
    id: i64,
) -> ApiResult<(bool, bool)> {
    let (is_moderator, is_organiser) = sqlx::query_as(
        "SELECT is_moderator, is_organiser FROM players WHERE id = ? AND game_id = ?",
    )
    .bind(id)
    .bind(viewer.game_id)
    .fetch_optional(db)
    .await?
    .ok_or(ApiError::NOT_FOUND)?;
    if is_moderator {
        viewer.require_organiser()?;
    }
    Ok((is_moderator, is_organiser))
}
