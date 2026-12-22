//! Decides what a moderator may see. Moderators play too, so:
//!
//! - missions about the viewer are reduced to a count;
//! - after the start nobody sees mission texts, and codes are listed by name,
//!   because the order of the circle would give away the targets.
//!
//! Every read for a moderator's screen goes through [`game_view`], and every
//! mission a moderator changes is looked up with [`find_visible_mission`].

use std::collections::HashMap;

use serde::Serialize;
use sqlx::SqliteConnection;

use crate::{
    auth::Viewer,
    draft::{DraftMission, DraftPlayer, MIN_PLAYERS, Readiness},
    error::{ApiError, ApiResult},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    name: String,
    me: Me,
    players: Vec<PlayerView>,
    #[serde(flatten)]
    phase: Phase,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Me {
    id: i64,
    name: String,
    is_organiser: bool,
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct PlayerView {
    id: i64,
    name: String,
    is_moderator: bool,
    is_organiser: bool,
    /// Only the organiser gets these, to share the links.
    #[serde(skip_serializing_if = "Option::is_none")]
    token: Option<String>,
}

#[derive(Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Phase {
    Setup {
        missions: Vec<MissionView>,
        hidden_about_me: usize,
        readiness: ReadinessView,
    },
    Started {
        codes: Vec<CodeView>,
        spare_count: usize,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MissionView {
    id: i64,
    text: String,
    target_id: Option<i64>,
    created_by: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadinessView {
    ready: bool,
    min_players: usize,
    moderators_without_mission: Vec<i64>,
    general_needed: usize,
    general_available: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CodeView {
    player: String,
    /// The card handed out at the start, followed by each replacement.
    codes: Vec<String>,
}

#[derive(sqlx::FromRow)]
struct MissionRow {
    id: i64,
    text: String,
    target_id: Option<i64>,
    created_by: Option<i64>,
}

pub async fn game_view(db: &mut SqliteConnection, viewer: Viewer) -> ApiResult<GameView> {
    let (name, status): (String, String) =
        sqlx::query_as("SELECT name, status FROM games WHERE id = ?")
            .bind(viewer.game_id)
            .fetch_one(&mut *db)
            .await?;

    let mut players: Vec<PlayerView> = sqlx::query_as(
        "SELECT id, name, is_moderator, is_organiser, token FROM players WHERE game_id = ?",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *db)
    .await?;
    players.sort_by_cached_key(|p| p.name.to_lowercase());

    let phase = if status == "setup" {
        setup_phase(db, &viewer, &players).await?
    } else {
        started_phase(db, &viewer).await?
    };

    if !viewer.is_organiser {
        players.iter_mut().for_each(|p| p.token = None);
    }
    Ok(GameView {
        name,
        me: Me {
            id: viewer.id,
            name: viewer.name,
            is_organiser: viewer.is_organiser,
        },
        players,
        phase,
    })
}

async fn setup_phase(
    db: &mut SqliteConnection,
    viewer: &Viewer,
    players: &[PlayerView],
) -> ApiResult<Phase> {
    let all: Vec<MissionRow> = sqlx::query_as(
        "SELECT id, text, target_id, created_by FROM missions WHERE game_id = ? ORDER BY id DESC",
    )
    .bind(viewer.game_id)
    .fetch_all(db)
    .await?;

    let draft_players: Vec<DraftPlayer> = players
        .iter()
        .map(|p| DraftPlayer {
            id: p.id,
            is_moderator: p.is_moderator,
        })
        .collect();
    let draft_missions: Vec<DraftMission> = all
        .iter()
        .map(|m| DraftMission {
            id: m.id,
            target_id: m.target_id,
        })
        .collect();
    let readiness = Readiness::check(&draft_players, &draft_missions);

    let (hidden, visible): (Vec<_>, Vec<_>) = all
        .into_iter()
        .partition(|m| m.target_id == Some(viewer.id));
    Ok(Phase::Setup {
        hidden_about_me: hidden.len(),
        missions: visible
            .into_iter()
            .map(|m| MissionView {
                id: m.id,
                text: m.text,
                target_id: m.target_id,
                created_by: m.created_by,
            })
            .collect(),
        readiness: ReadinessView {
            ready: readiness.is_ready(),
            min_players: MIN_PLAYERS,
            moderators_without_mission: readiness.moderators_without_mission,
            general_needed: readiness.general_needed,
            general_available: readiness.general_available,
        },
    })
}

async fn started_phase(db: &mut SqliteConnection, viewer: &Viewer) -> ApiResult<Phase> {
    let initial: Vec<(i64, String, String)> = sqlx::query_as(
        "SELECT a.id, p.name, m.code FROM assignments a
         JOIN players p ON p.id = a.holder_id
         JOIN missions m ON m.id = a.initial_mission_id
         WHERE a.game_id = ?",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *db)
    .await?;
    let swaps: Vec<(i64, String)> = sqlx::query_as(
        "SELECT s.assignment_id, m.code FROM swaps s
         JOIN missions m ON m.id = s.new_mission_id
         WHERE m.game_id = ? ORDER BY s.id",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *db)
    .await?;
    let spare_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM missions WHERE game_id = ? AND state = 'spare'")
            .bind(viewer.game_id)
            .fetch_one(db)
            .await?;

    let mut replacements: HashMap<i64, Vec<String>> = HashMap::new();
    for (assignment, code) in swaps {
        replacements.entry(assignment).or_default().push(code);
    }
    let mut codes: Vec<CodeView> = initial
        .into_iter()
        .map(|(assignment, player, code)| {
            let mut codes = vec![code];
            codes.extend(replacements.remove(&assignment).unwrap_or_default());
            CodeView { player, codes }
        })
        .collect();
    codes.sort_by_cached_key(|c| c.player.to_lowercase());

    Ok(Phase::Started {
        codes,
        spare_count: spare_count as usize,
    })
}

/// Finds a mission the viewer may edit and returns its current target.
/// A mission about the viewer is reported exactly like one that does not exist.
pub async fn find_visible_mission(
    db: &mut SqliteConnection,
    viewer: &Viewer,
    mission_id: i64,
) -> ApiResult<Option<i64>> {
    let target: Option<Option<i64>> =
        sqlx::query_scalar("SELECT target_id FROM missions WHERE id = ? AND game_id = ?")
            .bind(mission_id)
            .bind(viewer.game_id)
            .fetch_optional(db)
            .await?;
    target
        .filter(|target| *target != Some(viewer.id))
        .ok_or(ApiError::NOT_FOUND)
}
