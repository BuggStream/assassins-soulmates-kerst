//! Decides what a moderator may see. Moderators play too, so:
//!
//! - missions about the viewer are reduced to a count;
//! - after the start nobody sees mission texts, and codes are listed by name,
//!   because the order of the circle would give away the targets.
//!
//! Every read for a moderator's screen goes through [`game_view`], and every
//! mission a moderator changes is looked up with [`find_visible_mission`].
//!
//! The dashboard hangs on a public screen. [`dashboard_view`] gives it names
//! and kills only. The admin panel shows everything, see `routes/admin.rs`.

use std::collections::HashMap;

use serde::Serialize;
use sqlx::SqliteConnection;

use crate::{
    auth::Viewer,
    draft::{DraftMission, DraftPlayer, MIN_PLAYERS, Readiness},
    error::{ApiError, ApiResult},
    progress::Progress,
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
    #[serde(skip)]
    added_by: Option<i64>,
    /// See [`Viewer::may_edit`].
    #[sqlx(skip)]
    can_edit: bool,
    /// See [`Viewer::may_set_role`].
    #[sqlx(skip)]
    can_set_role: bool,
    /// Only for whoever may set this player's role, to share the link.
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
        living: Vec<LivingView>,
        out: Vec<OutView>,
        spare_count: usize,
        dashboard_token: String,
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
struct LivingView {
    id: i64,
    name: String,
    /// The card this player holds now: the one printed for its target at the
    /// start, followed by each replacement.
    codes: Vec<String>,
}

#[derive(Serialize)]
struct OutView {
    id: i64,
    name: String,
    /// `None` when the player stopped without being killed.
    killer: Option<String>,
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
        "SELECT id, name, is_moderator, is_organiser, added_by, token
         FROM players WHERE game_id = ?",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *db)
    .await?;
    players.sort_by_cached_key(|p| p.name.to_lowercase());

    let phase = if status == "setup" {
        setup_phase(db, &viewer, &players).await?
    } else {
        started_phase(db, &viewer, &players).await?
    };

    for player in &mut players {
        player.can_edit = viewer.may_edit(player.is_moderator);
        player.can_set_role = viewer.may_set_role(player.added_by);
        if !player.can_set_role {
            player.token = None;
        }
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

async fn started_phase(
    db: &mut SqliteConnection,
    viewer: &Viewer,
    players: &[PlayerView],
) -> ApiResult<Phase> {
    let cards: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT a.id, a.target_id, m.code FROM assignments a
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
            .fetch_one(&mut *db)
            .await?;
    let dashboard_token: String =
        sqlx::query_scalar("SELECT dashboard_token FROM games WHERE id = ?")
            .bind(viewer.game_id)
            .fetch_one(&mut *db)
            .await?;
    let progress = Progress::load(db, viewer.game_id).await?;
    let names: HashMap<i64, &str> = players.iter().map(|p| (p.id, p.name.as_str())).collect();
    let name = |id: i64| names.get(&id).copied().unwrap_or_default().to_owned();

    let mut replacements: HashMap<i64, Vec<String>> = HashMap::new();
    for (assignment, code) in swaps {
        replacements.entry(assignment).or_default().push(code);
    }
    let mut living: Vec<LivingView> = cards
        .into_iter()
        .filter_map(|(assignment, target_id, code)| {
            let id = progress.card_holder(target_id)?;
            let mut codes = vec![code];
            codes.extend(replacements.remove(&assignment).unwrap_or_default());
            Some(LivingView {
                id,
                name: name(id),
                codes,
            })
        })
        .collect();
    living.sort_by_cached_key(|p| p.name.to_lowercase());

    Ok(Phase::Started {
        living,
        out: progress
            .eliminations
            .iter()
            .rev()
            .map(|e| OutView {
                id: e.victim_id,
                name: name(e.victim_id),
                killer: e.killer_id.map(name),
            })
            .collect(),
        spare_count: spare_count as usize,
        dashboard_token,
    })
}

#[derive(Serialize)]
pub struct DashboardView {
    name: String,
    started: bool,
    living: Vec<String>,
    out: Vec<DashboardOut>,
    leaderboard: Vec<DashboardScore>,
    winner: Option<String>,
}

#[derive(Serialize)]
struct DashboardOut {
    name: String,
    killed: bool,
}

#[derive(Serialize)]
struct DashboardScore {
    name: String,
    kills: usize,
    out: bool,
}

pub async fn dashboard_view(db: &mut SqliteConnection, game_id: i64) -> ApiResult<DashboardView> {
    let (name, started): (String, bool) =
        sqlx::query_as("SELECT name, status = 'started' FROM games WHERE id = ?")
            .bind(game_id)
            .fetch_one(&mut *db)
            .await?;
    let mut view = DashboardView {
        name,
        started,
        living: vec![],
        out: vec![],
        leaderboard: vec![],
        winner: None,
    };
    if !started {
        return Ok(view);
    }

    let mut players: Vec<(i64, String)> =
        sqlx::query_as("SELECT id, name FROM players WHERE game_id = ?")
            .bind(game_id)
            .fetch_all(&mut *db)
            .await?;
    players.sort_by_cached_key(|(_, name)| name.to_lowercase());
    let progress = Progress::load(db, game_id).await?;
    let names: HashMap<i64, &str> = players.iter().map(|(id, n)| (*id, n.as_str())).collect();
    let mut kills: HashMap<i64, usize> = HashMap::new();
    for killer in progress.eliminations.iter().filter_map(|e| e.killer_id) {
        *kills.entry(killer).or_default() += 1;
    }

    view.living = players
        .iter()
        .filter(|(id, _)| !progress.is_out(*id))
        .map(|(_, name)| name.clone())
        .collect();
    view.out = progress
        .eliminations
        .iter()
        .rev()
        .map(|e| DashboardOut {
            name: names
                .get(&e.victim_id)
                .copied()
                .unwrap_or_default()
                .to_owned(),
            killed: e.killer_id.is_some(),
        })
        .collect();
    view.leaderboard = players
        .iter()
        .filter_map(|(id, name)| {
            Some(DashboardScore {
                name: name.clone(),
                kills: *kills.get(id)?,
                out: progress.is_out(*id),
            })
        })
        .collect();
    // Stable, so players with equal kills stay sorted by name.
    view.leaderboard
        .sort_by_key(|score| std::cmp::Reverse(score.kills));
    if progress.is_finished() {
        view.winner = view.living.first().cloned();
    }
    Ok(view)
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
