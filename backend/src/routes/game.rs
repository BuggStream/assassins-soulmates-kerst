use axum::{
    Json,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;
use tokio::sync::OwnedSemaphorePermit;

use super::{require_setup, require_started};
use crate::{
    AppState,
    auth::{DashboardGame, Viewer},
    draft::{self, DraftMission, DraftPlayer},
    error::{ApiError, ApiResult},
    input,
    pdf::{self, Card},
    progress::Progress,
    visibility::{DashboardView, GameView, dashboard_view, game_view},
};

pub async fn view(State(state): State<AppState>, viewer: Viewer) -> ApiResult<Json<GameView>> {
    let mut tx = state.db.begin().await?;
    Ok(Json(game_view(&mut tx, viewer).await?))
}

pub async fn dashboard(
    State(state): State<AppState>,
    DashboardGame(game_id): DashboardGame,
) -> ApiResult<Json<DashboardView>> {
    let mut tx = state.db.begin().await?;
    Ok(Json(dashboard_view(&mut tx, game_id).await?))
}

#[derive(Deserialize)]
pub struct Rename {
    name: String,
}

pub async fn rename(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<Rename>,
) -> ApiResult<StatusCode> {
    viewer.require_organiser()?;
    let name = input::game_name(&body.name)?;
    sqlx::query("UPDATE games SET name = ? WHERE id = ?")
        .bind(name)
        .bind(viewer.game_id)
        .execute(&state.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn missions_in_state(
    db: &mut SqliteConnection,
    game_id: i64,
    mission_state: &str,
) -> ApiResult<Vec<DraftMission>> {
    let rows: Vec<(i64, Option<i64>)> =
        sqlx::query_as("SELECT id, target_id FROM missions WHERE game_id = ? AND state = ?")
            .bind(game_id)
            .bind(mission_state)
            .fetch_all(db)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, target_id)| DraftMission { id, target_id })
        .collect())
}

/// Draws the circle and gives every mission, spares included, its code.
pub async fn start(State(state): State<AppState>, viewer: Viewer) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    require_setup(&mut tx, viewer.game_id).await?;

    let players: Vec<DraftPlayer> =
        sqlx::query_as("SELECT id, is_moderator FROM players WHERE game_id = ?")
            .bind(viewer.game_id)
            .fetch_all(&mut *tx)
            .await?
            .into_iter()
            .map(|(id, is_moderator)| DraftPlayer { id, is_moderator })
            .collect();
    let missions = missions_in_state(&mut tx, viewer.game_id, "spare").await?;

    let assignments = draft::draft(&players, &missions, &mut rand::rng())
        .ok_or(ApiError::conflict("not_ready"))?;
    let codes = draft::unique_codes(missions.len(), &mut rand::rng());

    for (mission, code) in missions.iter().zip(codes) {
        sqlx::query("UPDATE missions SET code = ? WHERE id = ?")
            .bind(code)
            .bind(mission.id)
            .execute(&mut *tx)
            .await?;
    }
    for assignment in assignments {
        sqlx::query(
            "INSERT INTO assignments (game_id, holder_id, target_id, initial_mission_id, mission_id)
             VALUES (?1, ?2, ?3, ?4, ?4)",
        )
        .bind(viewer.game_id)
        .bind(assignment.holder_id)
        .bind(assignment.target_id)
        .bind(assignment.mission_id)
        .execute(&mut *tx)
        .await?;
        set_mission_state(&mut tx, assignment.mission_id, "active").await?;
    }
    sqlx::query("UPDATE games SET status = 'started' WHERE id = ?")
        .bind(viewer.game_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_mission_state(
    db: &mut SqliteConnection,
    mission_id: i64,
    mission_state: &str,
) -> ApiResult<()> {
    sqlx::query("UPDATE missions SET state = ? WHERE id = ?")
        .bind(mission_state)
        .bind(mission_id)
        .execute(db)
        .await?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reopen {
    /// Must match the game name, so nobody voids printed cards by accident.
    confirm_name: String,
}

/// Ignores case, and the curly quotes that phones make of straight ones.
fn comparable(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .replace(['‘', '’'], "'")
        .replace(['“', '”', '„'], "\"")
}

impl Reopen {
    pub(super) async fn check(&self, db: &mut SqliteConnection, game_id: i64) -> ApiResult<()> {
        let name: String = sqlx::query_scalar("SELECT name FROM games WHERE id = ?")
            .bind(game_id)
            .fetch_one(db)
            .await?;
        if comparable(&name) != comparable(&self.confirm_name) {
            return Err(ApiError::invalid("wrong_confirmation"));
        }
        Ok(())
    }
}

/// Undoes the draft. All codes and eliminations are discarded and setup is
/// unlocked again, except that a Soulmates draw keeps the players locked.
pub async fn reopen(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<Reopen>,
) -> ApiResult<StatusCode> {
    viewer.require_organiser()?;

    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;
    body.check(&mut tx, viewer.game_id).await?;
    for statement in [
        "DELETE FROM eliminations WHERE game_id = ?",
        "DELETE FROM assignments WHERE game_id = ?",
        "UPDATE missions SET code = NULL, state = 'spare' WHERE game_id = ?",
        "UPDATE games SET status = 'setup', ended = 0 WHERE id = ?",
    ] {
        sqlx::query(statement)
            .bind(viewer.game_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ends the game because time is up. Whoever is still in and has the most kills
/// wins, so one of them must have scored.
pub async fn end(State(state): State<AppState>, viewer: Viewer) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;
    let progress = Progress::load(&mut tx, viewer.game_id).await?;
    progress.require_unfinished()?;
    if progress.leaders().is_empty() {
        return Err(ApiError::conflict("nobody_scored"));
    }
    set_ended(&mut tx, viewer.game_id, true).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Continues a game that was ended, for example to report a late kill.
pub async fn resume(State(state): State<AppState>, viewer: Viewer) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;
    set_ended(&mut tx, viewer.game_id, false).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_ended(db: &mut SqliteConnection, game_id: i64, ended: bool) -> ApiResult<()> {
    sqlx::query("UPDATE games SET ended = ? WHERE id = ?")
        .bind(ended)
        .bind(game_id)
        .execute(db)
        .await?;
    Ok(())
}

#[derive(Deserialize)]
pub struct Swap {
    code: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Swapped {
    old_code: String,
    new_code: String,
}

/// Replaces a card in play. The response is only a code, because the moderator
/// asking may be the target.
pub async fn swap(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<Swap>,
) -> ApiResult<Json<Swapped>> {
    let old_code = body.code.trim().to_uppercase();

    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;

    let (old_id, mission_state): (i64, String) =
        sqlx::query_as("SELECT id, state FROM missions WHERE game_id = ? AND code = ?")
            .bind(viewer.game_id)
            .bind(&old_code)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(ApiError::invalid("unknown_code"))?;
    match mission_state.as_str() {
        "active" => {}
        "retired" => return Err(ApiError::conflict("code_already_swapped")),
        _ => return Err(ApiError::conflict("code_not_in_play")),
    }

    let (assignment_id, target_id): (i64, i64) =
        sqlx::query_as("SELECT id, target_id FROM assignments WHERE mission_id = ?")
            .bind(old_id)
            .fetch_one(&mut *tx)
            .await?;
    let progress = Progress::load(&mut tx, viewer.game_id).await?;
    progress.require_unfinished()?;
    if progress.is_out(target_id) {
        return Err(ApiError::conflict("card_finished"));
    }
    let spares = missions_in_state(&mut tx, viewer.game_id, "spare").await?;
    let new_id = draft::pick_replacement(target_id, &spares, &mut rand::rng())
        .ok_or(ApiError::conflict("no_spare_left"))?;

    sqlx::query("UPDATE assignments SET mission_id = ? WHERE id = ?")
        .bind(new_id)
        .bind(assignment_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO swaps (assignment_id, old_mission_id, new_mission_id, swapped_by)
         VALUES (?, ?, ?, ?)",
    )
    .bind(assignment_id)
    .bind(old_id)
    .bind(new_id)
    .bind(viewer.id)
    .execute(&mut *tx)
    .await?;
    set_mission_state(&mut tx, old_id, "retired").await?;
    set_mission_state(&mut tx, new_id, "active").await?;
    let new_code: String = sqlx::query_scalar("SELECT code FROM missions WHERE id = ?")
        .bind(new_id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(Swapped { old_code, new_code }))
}

/// All cards, sorted by code so that their order says nothing about the circle.
/// Targets come from the original draft, so a reprint matches the first print
/// even after swaps.
pub async fn cards_pdf(State(state): State<AppState>, viewer: Viewer) -> ApiResult<Response> {
    let turn = state
        .pdf_turn
        .acquire_owned()
        .await
        .map_err(anyhow::Error::from)?;
    let mut tx = state.db.begin().await?;
    require_started(&mut tx, viewer.game_id).await?;
    let cards: Vec<Card> = sqlx::query_as(
        "SELECT m.code, m.text AS mission, p.name AS target FROM missions m
         LEFT JOIN assignments a ON a.initial_mission_id = m.id
         LEFT JOIN players p ON p.id = COALESCE(m.target_id, a.target_id)
         WHERE m.game_id = ? ORDER BY m.code",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *tx)
    .await?;
    drop(tx);

    pdf_response(turn, "missiekaarten.pdf", move || pdf::render(&cards)).await
}

/// Takes the turn to make a PDF, so that nobody else starts one meanwhile.
pub(super) async fn pdf_response(
    turn: OwnedSemaphorePermit,
    file_name: &str,
    render: impl FnOnce() -> anyhow::Result<Vec<u8>> + Send + 'static,
) -> ApiResult<Response> {
    let bytes = tokio::task::spawn_blocking(move || {
        // Rendering goes on when the client hangs up, so the turn ends here.
        let _turn = turn;
        render()
    })
    .await
    .map_err(anyhow::Error::from)??;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{file_name}\""),
            ),
        ],
        bytes,
    )
        .into_response())
}
