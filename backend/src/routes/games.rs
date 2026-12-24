use std::collections::HashMap;

use anyhow::Context;
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;

use super::require_started;
use crate::{
    AppState,
    auth::{Viewer, Visitor, new_token},
    error::{ApiError, ApiResult},
    input,
};

/// Far more than needed. Stops anyone with a link from filling the disk with copies.
const MAX_GAMES: i64 = 100;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateGame {
    name: String,
    organiser_name: String,
    password: String,
}

#[derive(Serialize)]
pub struct CreatedGame {
    token: String,
}

/// Creates a game with its organiser as first player and moderator.
pub async fn create(
    State(state): State<AppState>,
    visitor: Visitor,
    Json(body): Json<CreateGame>,
) -> ApiResult<(StatusCode, Json<CreatedGame>)> {
    state.create_gate.check(visitor, &body.password)?;
    let name = input::game_name(&body.name)?;
    let organiser = input::player_name(&body.organiser_name)?;
    let token = new_token();

    let mut tx = state.db.begin().await?;
    let game_id = insert_game(&mut tx, &name).await?;
    sqlx::query(
        "INSERT INTO players (game_id, name, is_moderator, is_organiser, token)
         VALUES (?, ?, 1, 1, ?)",
    )
    .bind(game_id)
    .bind(organiser)
    .bind(&token)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(CreatedGame { token })))
}

async fn insert_game(db: &mut SqliteConnection, name: &str) -> ApiResult<i64> {
    let games: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM games")
        .fetch_one(&mut *db)
        .await?;
    if games >= MAX_GAMES {
        return Err(ApiError::conflict("too_many_games"));
    }
    let result = sqlx::query("INSERT INTO games (name, dashboard_token) VALUES (?, ?)")
        .bind(name)
        .bind(new_token())
        .execute(db)
        .await?;
    Ok(result.last_insert_rowid())
}

#[derive(Deserialize)]
pub struct CopyGame {
    name: String,
}

#[derive(sqlx::FromRow)]
struct PlayerRow {
    id: i64,
    name: String,
    is_moderator: bool,
    helps_soulmates: bool,
}

#[derive(sqlx::FromRow)]
struct MissionRow {
    text: String,
    target_id: Option<i64>,
    created_by: Option<i64>,
}

/// Starts a new game with the same players and missions, ready to edit. Whoever
/// makes the copy becomes its organiser. Copies only what was typed in, so
/// nothing in it hints at the old draw.
pub async fn copy(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<CopyGame>,
) -> ApiResult<(StatusCode, Json<CreatedGame>)> {
    let name = input::game_name(&body.name)?;

    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;
    let game_id = insert_game(&mut tx, &name).await?;

    let players: Vec<PlayerRow> = sqlx::query_as(
        "SELECT id, name, is_moderator, helps_soulmates FROM players WHERE game_id = ? ORDER BY id",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *tx)
    .await?;
    let mut organiser_token = None;
    let mut new_ids: HashMap<i64, i64> = HashMap::new();
    for player in players {
        let token = player.is_moderator.then(new_token);
        let is_organiser = player.id == viewer.id;
        let new_id = sqlx::query(
            "INSERT INTO players (game_id, name, is_moderator, is_organiser, token, helps_soulmates)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(game_id)
        .bind(player.name)
        .bind(player.is_moderator)
        .bind(is_organiser)
        .bind(&token)
        .bind(player.helps_soulmates)
        .execute(&mut *tx)
        .await?
        .last_insert_rowid();
        new_ids.insert(player.id, new_id);
        if is_organiser {
            organiser_token = token;
        }
    }

    let missions: Vec<MissionRow> = sqlx::query_as(
        "SELECT text, target_id, created_by FROM missions WHERE game_id = ? ORDER BY id",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *tx)
    .await?;
    let new_id = |old: Option<i64>| old.and_then(|id| new_ids.get(&id).copied());
    for mission in missions {
        sqlx::query(
            "INSERT INTO missions (game_id, text, target_id, created_by) VALUES (?, ?, ?, ?)",
        )
        .bind(game_id)
        .bind(mission.text)
        .bind(new_id(mission.target_id))
        .bind(new_id(mission.created_by))
        .execute(&mut *tx)
        .await?;
    }
    // Others could make themselves a helper in the copy, and read the codewords
    // of the game they are still playing.
    if viewer.helps_soulmates {
        sqlx::query(
            "INSERT INTO codewords (game_id, word)
             SELECT ?, word FROM codewords WHERE game_id = ? ORDER BY id",
        )
        .bind(game_id)
        .bind(viewer.game_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    let token = organiser_token.context("viewer is not in the game")?;
    Ok((StatusCode::CREATED, Json(CreatedGame { token })))
}
