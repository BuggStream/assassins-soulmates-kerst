//! The admin panel: every game on this server, with all its secrets. Nothing is
//! hidden here, unlike in `visibility.rs`. Of the moderators' links it only gives
//! the organiser's, and only when asked for.
//!
//! Games are addressed by their dashboard token. SQLite gives the id of a
//! deleted game to a new one, so an outdated screen could delete the wrong game.

use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

use crate::{
    AppState,
    auth::{Admin, Visitor},
    error::{ApiError, ApiResult},
    progress::Progress,
};

#[derive(Deserialize)]
pub struct LogIn {
    password: String,
}

#[derive(Serialize)]
pub struct Session {
    token: String,
}

pub async fn log_in(
    State(state): State<AppState>,
    visitor: Visitor,
    Json(body): Json<LogIn>,
) -> ApiResult<(StatusCode, Json<Session>)> {
    let token = state.admin_gate.log_in(visitor, &body.password)?;
    Ok((StatusCode::CREATED, Json(Session { token })))
}

pub async fn log_out(State(state): State<AppState>, admin: Admin) -> StatusCode {
    state.admin_gate.log_out(&admin.token);
    StatusCode::NO_CONTENT
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GameSummary {
    key: String,
    name: String,
    /// `setup`, `started` or `finished`.
    status: String,
    created_at: String,
    players: i64,
    missions: i64,
    out: i64,
}

/// Newest first, with finished games at the end.
pub async fn list(State(state): State<AppState>, _: Admin) -> ApiResult<Json<Vec<GameSummary>>> {
    let games = sqlx::query_as(
        "SELECT *, CASE
                WHEN NOT is_started THEN 'setup'
                WHEN ended OR players - out <= 1 THEN 'finished'
                ELSE 'started'
            END AS status
         FROM (
            SELECT id, dashboard_token AS key, name, ended, status = 'started' AS is_started,
                strftime('%Y-%m-%dT%H:%M:%SZ', created_at) AS created_at,
                (SELECT COUNT(*) FROM players WHERE game_id = games.id) AS players,
                (SELECT COUNT(*) FROM missions WHERE game_id = games.id) AS missions,
                (SELECT COUNT(*) FROM eliminations WHERE game_id = games.id) AS out
            FROM games
         )
         ORDER BY status = 'finished', id DESC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(games))
}

#[derive(Serialize)]
pub struct GameDetails {
    players: Vec<PlayerDetails>,
    missions: Vec<MissionDetails>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayerDetails {
    name: String,
    is_moderator: bool,
    is_organiser: bool,
    is_out: bool,
    /// `None` for somebody who is out means they stopped without being killed.
    killer: Option<String>,
    kills: usize,
    /// The card this player is hunting with now.
    card: Option<CardDetails>,
}

#[derive(Serialize)]
struct CardDetails {
    target: String,
    mission: String,
    code: Option<String>,
}

#[derive(Serialize)]
struct MissionDetails {
    text: String,
    /// `None` for a general mission without a target so far.
    target: Option<String>,
    author: Option<String>,
    code: Option<String>,
    state: MissionState,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum MissionState {
    Spare,
    InPlay,
    /// Its target is out, or the game is over.
    Done,
    Swapped,
}

#[derive(sqlx::FromRow)]
struct PlayerRow {
    id: i64,
    name: String,
    is_moderator: bool,
    is_organiser: bool,
}

#[derive(sqlx::FromRow)]
struct MissionRow {
    text: String,
    target_id: Option<i64>,
    created_by: Option<i64>,
    code: Option<String>,
    state: String,
    /// Whom the card with this mission is about, for a mission in use.
    card_target: Option<i64>,
}

pub async fn view(
    State(state): State<AppState>,
    _: Admin,
    Path(key): Path<String>,
) -> ApiResult<Json<GameDetails>> {
    let mut tx = state.db.begin().await?;
    let game_id: i64 = sqlx::query_scalar("SELECT id FROM games WHERE dashboard_token = ?")
        .bind(key)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let mut players: Vec<PlayerRow> = sqlx::query_as(
        "SELECT id, name, is_moderator, is_organiser FROM players WHERE game_id = ?",
    )
    .bind(game_id)
    .fetch_all(&mut *tx)
    .await?;
    players.sort_by_cached_key(|p| p.name.to_lowercase());
    let missions: Vec<MissionRow> = sqlx::query_as(
        "SELECT m.text, m.target_id, m.created_by, m.code, m.state, a.target_id AS card_target
         FROM missions m LEFT JOIN assignments a ON a.mission_id = m.id
         WHERE m.game_id = ? ORDER BY m.id DESC",
    )
    .bind(game_id)
    .fetch_all(&mut *tx)
    .await?;
    let progress = Progress::load(&mut tx, game_id).await?;

    let names: HashMap<i64, &str> = players.iter().map(|p| (p.id, p.name.as_str())).collect();
    let name = |id: i64| names.get(&id).copied().unwrap_or_default().to_owned();

    let mut cards: HashMap<i64, CardDetails> = HashMap::new();
    let missions = missions
        .into_iter()
        .map(|mission| {
            // The last survivor holds the card about themselves: nobody left to hunt.
            let hunt = mission.card_target.and_then(|target| {
                let holder = progress.card_holder(target)?;
                (holder != target).then_some((holder, target))
            });
            if let Some((holder, target)) = hunt {
                let card = CardDetails {
                    target: name(target),
                    mission: mission.text.clone(),
                    code: mission.code.clone(),
                };
                cards.insert(holder, card);
            }
            MissionDetails {
                text: mission.text,
                target: mission.target_id.or(mission.card_target).map(name),
                author: mission.created_by.map(name),
                code: mission.code,
                state: match mission.state.as_str() {
                    "retired" => MissionState::Swapped,
                    "active" if hunt.is_some() => MissionState::InPlay,
                    "active" => MissionState::Done,
                    _ => MissionState::Spare,
                },
            }
        })
        .collect();

    let eliminations = &progress.eliminations;
    let players = players
        .iter()
        .map(|player| PlayerDetails {
            name: player.name.clone(),
            is_moderator: player.is_moderator,
            is_organiser: player.is_organiser,
            is_out: progress.is_out(player.id),
            killer: eliminations
                .iter()
                .find(|e| e.victim_id == player.id)
                .and_then(|e| e.killer_id)
                .map(name),
            kills: eliminations
                .iter()
                .filter(|e| e.killer_id == Some(player.id))
                .count(),
            card: cards.remove(&player.id),
        })
        .collect();
    Ok(Json(GameDetails { players, missions }))
}

#[derive(Serialize)]
pub struct OrganiserLink {
    token: String,
}

/// Lets the admin into a game as its organiser.
pub async fn organiser_link(
    State(state): State<AppState>,
    _: Admin,
    Path(key): Path<String>,
) -> ApiResult<Json<OrganiserLink>> {
    let token = sqlx::query_scalar(
        "SELECT players.token FROM players JOIN games ON games.id = players.game_id
         WHERE games.dashboard_token = ? AND players.is_organiser",
    )
    .bind(key)
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::NOT_FOUND)?;
    Ok(Json(OrganiserLink { token }))
}

/// Deletes a game for good. Everything in it goes along, so all its links stop
/// working.
pub async fn delete(
    State(state): State<AppState>,
    _: Admin,
    Path(key): Path<String>,
) -> ApiResult<StatusCode> {
    let result = sqlx::query("DELETE FROM games WHERE dashboard_token = ?")
        .bind(key)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}
