//! Decides what a moderator may see. Moderators play too, so:
//!
//! - missions about the viewer are reduced to a count;
//! - after the start nobody sees mission texts, and codes are listed by name,
//!   because the order of the circle would give away the targets.
//!
//! - only moderators who help with Soulmates, and so don't play it, get its
//!   codewords, pairs and codes.
//!
//! Every read for a moderator's screen goes through [`game_view`], and every
//! mission a moderator changes is looked up with [`find_visible_mission`].
//!
//! The dashboard hangs on a public screen. [`dashboard_view`] gives it names
//! and kills only, until the game is over. Then it also gets the whole story,
//! see [`Recap`]. The scores of Soulmates have a public screen too, for which
//! [`soulmates_board_view`] leaves out everything that a helper hasn't revealed
//! yet. The admin panel shows everything about Assassins, see `routes/admin.rs`.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use sqlx::SqliteConnection;

use crate::{
    auth::Viewer,
    draft::{DraftMission, DraftPlayer, MIN_PLAYERS, Readiness},
    error::{ApiError, ApiResult},
    progress::Progress,
    scores::{Part, Person, Place, Scoring, Stage, Team, reveal, reveal_steps},
    soulmates::{self, HeldCard},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    name: String,
    me: Me,
    players: Vec<PlayerView>,
    dashboard_token: String,
    /// Locks the players, so everybody may know.
    soulmates_drawn: bool,
    /// Only for moderators who help with Soulmates.
    #[serde(skip_serializing_if = "Option::is_none")]
    soulmates: Option<SoulmatesView>,
    #[serde(flatten)]
    phase: Phase,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Me {
    id: i64,
    name: String,
    is_organiser: bool,
    helps_soulmates: bool,
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct PlayerView {
    id: i64,
    name: String,
    is_moderator: bool,
    is_organiser: bool,
    helps_soulmates: bool,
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
        living: Vec<LivingView>,
        out: Vec<OutView>,
        spare_count: usize,
        /// Time was up before one player was left.
        ended: bool,
        /// Empty as long as the game goes on.
        winners: Vec<String>,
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
    let (name, status, dashboard_token): (String, String, String) =
        sqlx::query_as("SELECT name, status, dashboard_token FROM games WHERE id = ?")
            .bind(viewer.game_id)
            .fetch_one(&mut *db)
            .await?;

    let mut players: Vec<PlayerView> = sqlx::query_as(
        "SELECT id, name, is_moderator, is_organiser, helps_soulmates, token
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

    let soulmates_drawn = soulmates_drawn(db, viewer.game_id).await?;
    let soulmates = if viewer.helps_soulmates {
        Some(soulmates_view(db, viewer.game_id, &players, soulmates_drawn).await?)
    } else {
        None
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
            helps_soulmates: viewer.helps_soulmates,
        },
        players,
        dashboard_token,
        soulmates_drawn,
        soulmates,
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
        ended: progress.ended,
        winners: winners(&progress, players.iter().map(|p| (p.id, p.name.as_str()))),
    })
}

/// The cards exist from the draw until it is undone.
pub async fn soulmates_drawn(db: &mut SqliteConnection, game_id: i64) -> ApiResult<bool> {
    Ok(
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM soulmate_cards WHERE game_id = ?)")
            .bind(game_id)
            .fetch_one(db)
            .await?,
    )
}

#[derive(Serialize)]
struct SoulmatesView {
    /// Players who are not there. Never a helper.
    absent: Vec<i64>,
    #[serde(flatten)]
    phase: SoulmatesPhase,
}

#[derive(Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum SoulmatesPhase {
    Setup {
        /// Newest first.
        codewords: Vec<CodewordView>,
        /// How many players need a soulmate.
        playing: usize,
        min_players: usize,
        ready: bool,
    },
    Drawn {
        holders: Vec<HolderView>,
        /// Who plays with which codeword now, helpers who stand in included.
        /// Just one player if the other card was replaced.
        pairs: Vec<PairView>,
        spares: Vec<SpareView>,
        /// Players who are there, but whose soulmate isn't.
        alone: Vec<AloneView>,
        stand_ins: Vec<StandInView>,
        /// `None` as long as Soulmates is still being played.
        scoring: Option<ScoringView>,
    },
}

#[derive(Serialize, sqlx::FromRow)]
struct CodewordView {
    id: i64,
    word: String,
}

#[derive(Serialize)]
struct HolderView {
    id: i64,
    name: String,
    /// The last one is valid. The others were replaced by a spare. Empty for
    /// somebody who was absent during the draw.
    codes: Vec<String>,
}

#[derive(Serialize)]
struct PairView {
    word: String,
    players: Vec<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AloneView {
    id: i64,
    name: String,
    /// The other card with this player's codeword, for somebody to stand in.
    /// `None` for somebody who was absent during the draw and has no card.
    other_code: Option<String>,
}

/// A helper who plays as somebody's soulmate.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StandInView {
    player_id: i64,
    name: String,
    code: String,
    helper: String,
    helper_code: String,
}

#[derive(Serialize)]
struct SpareView {
    word: String,
    codes: Vec<String>,
}

/// Everything after the end, also the scores that are still secret.
#[derive(Serialize)]
struct ScoringView {
    stage: Stage,
    /// Sorted by codeword, to look up what is on a form.
    pairs: Vec<ScoringPair>,
    /// One for every team.
    forms: Vec<FormView>,
    /// Only while revealing.
    reveal: Option<RevealView>,
}

#[derive(Serialize)]
struct ScoringPair {
    word: String,
    found: bool,
    people: Vec<PersonView>,
}

#[derive(Serialize)]
struct PersonView {
    code: String,
    name: String,
}

#[derive(Serialize)]
struct FormView {
    people: Vec<PersonView>,
    /// The codes of everybody whose codeword is right. `None` if not checked yet.
    guessed: Option<Vec<String>>,
}

#[derive(Serialize)]
struct RevealView {
    revealed: usize,
    steps: usize,
    /// Best first.
    places: Vec<PlaceView>,
}

#[derive(Serialize)]
struct PlaceView {
    rank: usize,
    score: i64,
    teams: Vec<TeamView>,
}

#[derive(Serialize)]
struct TeamView {
    names: Vec<String>,
    parts: Vec<Part>,
}

#[derive(sqlx::FromRow)]
struct SoulmateCardRow {
    codeword_id: i64,
    word: String,
    code: String,
    holder_id: Option<i64>,
    replaced: bool,
    stand_in_id: Option<i64>,
}

async fn soulmates_view(
    db: &mut SqliteConnection,
    game_id: i64,
    players: &[PlayerView],
    drawn: bool,
) -> ApiResult<SoulmatesView> {
    let absent: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM players WHERE game_id = ? AND soulmates_absent")
            .bind(game_id)
            .fetch_all(&mut *db)
            .await?;
    let phase = if drawn {
        drawn_soulmates(db, game_id, players, &absent).await?
    } else {
        let codewords: Vec<CodewordView> =
            sqlx::query_as("SELECT id, word FROM codewords WHERE game_id = ? ORDER BY id DESC")
                .bind(game_id)
                .fetch_all(db)
                .await?;
        let playing = players
            .iter()
            .filter(|p| !p.helps_soulmates && !absent.contains(&p.id))
            .count();
        SoulmatesPhase::Setup {
            ready: soulmates::is_ready(playing, codewords.len()),
            codewords,
            playing,
            min_players: soulmates::MIN_PLAYERS,
        }
    };
    Ok(SoulmatesView { absent, phase })
}

async fn drawn_soulmates(
    db: &mut SqliteConnection,
    game_id: i64,
    players: &[PlayerView],
    absent: &[i64],
) -> ApiResult<SoulmatesPhase> {
    let cards: Vec<SoulmateCardRow> = sqlx::query_as(
        "SELECT c.codeword_id, w.word, c.code, c.holder_id, c.replaced, c.stand_in_id
         FROM soulmate_cards c JOIN codewords w ON w.id = c.codeword_id
         WHERE c.game_id = ? ORDER BY c.replaced DESC, c.code",
    )
    .bind(game_id)
    .fetch_all(&mut *db)
    .await?;
    let held: Vec<HeldCard> = cards
        .iter()
        .filter_map(|card| {
            Some(HeldCard {
                codeword_id: card.codeword_id,
                holder_id: card.holder_id?,
                replaced: card.replaced,
            })
        })
        .collect();
    let other_code = |player_id: i64| {
        let own = cards
            .iter()
            .find(|card| card.holder_id == Some(player_id) && !card.replaced)?;
        cards
            .iter()
            .find(|card| card.codeword_id == own.codeword_id && card.code != own.code)
            .map(|card| card.code.clone())
    };
    let present: Vec<i64> = players
        .iter()
        .filter(|p| !p.helps_soulmates && !absent.contains(&p.id))
        .map(|p| p.id)
        .collect();
    let stand_in_words: HashSet<i64> = cards
        .iter()
        .filter(|card| card.stand_in_id.is_some())
        .map(|card| card.codeword_id)
        .collect();
    let alone_ids = soulmates::without_soulmate(&present, &held, &stand_in_words);
    // The players are sorted by name.
    let alone = players
        .iter()
        .filter(|p| alone_ids.contains(&p.id))
        .map(|p| AloneView {
            id: p.id,
            name: p.name.clone(),
            other_code: other_code(p.id),
        })
        .collect();
    let stand_ins = players
        .iter()
        .filter_map(|p| {
            let own = cards
                .iter()
                .find(|card| card.holder_id == Some(p.id) && !card.replaced)?;
            let other = cards
                .iter()
                .find(|card| card.codeword_id == own.codeword_id && card.code != own.code)?;
            let helper = players.iter().find(|h| Some(h.id) == other.stand_in_id)?;
            Some(StandInView {
                player_id: p.id,
                name: p.name.clone(),
                code: own.code.clone(),
                helper: helper.name.clone(),
                helper_code: other.code.clone(),
            })
        })
        .collect();

    let mut codes: HashMap<i64, Vec<String>> = HashMap::new();
    let mut words: HashMap<i64, Vec<SoulmateCardRow>> = HashMap::new();
    for card in cards {
        if let Some(holder) = card.holder_id {
            codes.entry(holder).or_default().push(card.code.clone());
        }
        words.entry(card.codeword_id).or_default().push(card);
    }
    let mut pairs = vec![];
    let mut spares = vec![];
    for cards in words.into_values() {
        let word = cards[0].word.clone();
        if cards.iter().all(|card| card.holder_id.is_none()) {
            let codes = cards.into_iter().map(|card| card.code).collect();
            spares.push(SpareView { word, codes });
            continue;
        }
        let holders: Vec<i64> = cards
            .iter()
            .filter_map(|card| {
                card.stand_in_id
                    .or(card.holder_id.filter(|_| !card.replaced))
            })
            .collect();
        // Somebody who shows up late still plays with the old codeword.
        if holders.len() == 2 || holders.iter().any(|id| present.contains(id)) {
            pairs.push(PairView {
                word,
                players: holders,
            });
        }
    }
    pairs.sort_by_cached_key(|pair| pair.word.to_lowercase());
    spares.sort_by_cached_key(|spare| spare.word.to_lowercase());
    Ok(SoulmatesPhase::Drawn {
        holders: players
            .iter()
            .filter(|p| !p.helps_soulmates)
            .map(|p| HolderView {
                id: p.id,
                name: p.name.clone(),
                codes: codes.remove(&p.id).unwrap_or_default(),
            })
            .collect(),
        pairs,
        spares,
        alone,
        stand_ins,
        scoring: scoring_view(Scoring::load(db, game_id).await?),
    })
}

fn scoring_view(scoring: Scoring) -> Option<ScoringView> {
    if scoring.stage == Stage::Playing {
        return None;
    }
    let people = |people: &[Person]| -> Vec<PersonView> {
        people
            .iter()
            .map(|person| PersonView {
                code: person.code.clone(),
                name: person.name.clone(),
            })
            .collect()
    };
    let mut pairs: Vec<ScoringPair> = scoring
        .pairs
        .iter()
        .map(|pair| ScoringPair {
            word: pair.word.clone(),
            found: pair.found,
            people: people(&pair.people),
        })
        .collect();
    pairs.sort_by_cached_key(|pair| pair.word.to_lowercase());
    let everybody: Vec<&Person> = scoring.pairs.iter().flat_map(|p| &p.people).collect();
    let forms = scoring
        .teams
        .iter()
        .map(|team| FormView {
            people: people(&team.people),
            guessed: team.guessed.as_ref().map(|cards| {
                everybody
                    .iter()
                    .filter(|person| cards.contains(&person.card_id))
                    .map(|person| person.code.clone())
                    .collect()
            }),
        })
        .collect();
    let reveal = (scoring.stage == Stage::Revealing).then(|| {
        let places = scoring.places();
        RevealView {
            revealed: scoring.revealed,
            steps: reveal_steps(&places),
            places: place_views(&scoring, &places),
        }
    });
    Some(ScoringView {
        stage: scoring.stage,
        pairs,
        forms,
        reveal,
    })
}

fn place_views(scoring: &Scoring, places: &[Place]) -> Vec<PlaceView> {
    places
        .iter()
        .map(|place| PlaceView {
            rank: place.rank,
            score: place.score,
            teams: place
                .teams
                .iter()
                .map(|&index| {
                    let team = &scoring.teams[index];
                    TeamView {
                        names: names_of(team),
                        parts: scoring.parts(team),
                    }
                })
                .collect(),
        })
        .collect()
}

fn names_of(team: &Team) -> Vec<String> {
    team.people.iter().map(|p| p.name.clone()).collect()
}

fn winners<'a>(progress: &Progress, players: impl Iterator<Item = (i64, &'a str)>) -> Vec<String> {
    players
        .filter(|(id, _)| progress.is_winner(*id))
        .map(|(_, name)| name.to_owned())
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardView {
    name: String,
    started: bool,
    /// Before the start this is everybody who signed up.
    living: Vec<String>,
    out: Vec<DashboardOut>,
    leaderboard: Vec<DashboardScore>,
    /// Empty as long as the game goes on.
    winners: Vec<String>,
    /// Holds every mission that was played, so only for a finished game.
    recap: Option<Recap>,
    /// There is a screen with the scores of Soulmates.
    soulmates_ended: bool,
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

/// The whole game, to replay it. Players are given by their place in the circle.
#[derive(Serialize)]
struct Recap {
    /// Each player hunts the next one, and the last hunts the first.
    circle: Vec<RecapPlayer>,
    steps: Vec<RecapStep>,
}

#[derive(Serialize)]
struct RecapPlayer {
    name: String,
    /// What others had to make this player do. All but the last were swapped.
    missions: Vec<String>,
}

#[derive(Serialize)]
struct RecapStep {
    victim: usize,
    /// `None` when the player stopped without being killed.
    killer: Option<usize>,
}

async fn recap(
    db: &mut SqliteConnection,
    game_id: i64,
    progress: &Progress,
    names: &HashMap<i64, &str>,
) -> ApiResult<Recap> {
    let cards: Vec<(i64, String)> = sqlx::query_as(
        "SELECT target_id, text FROM (
            SELECT a.target_id, m.text, 0 AS swap FROM assignments a
            JOIN missions m ON m.id = a.initial_mission_id
            WHERE a.game_id = ?1
            UNION ALL
            SELECT a.target_id, m.text, s.id AS swap FROM swaps s
            JOIN assignments a ON a.id = s.assignment_id
            JOIN missions m ON m.id = s.new_mission_id
            WHERE a.game_id = ?1
         ) ORDER BY swap",
    )
    .bind(game_id)
    .fetch_all(db)
    .await?;
    let mut missions: HashMap<i64, Vec<String>> = HashMap::new();
    for (target_id, text) in cards {
        missions.entry(target_id).or_default().push(text);
    }

    let order = progress.hunting_order();
    let places: HashMap<i64, usize> = order.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    Ok(Recap {
        circle: order
            .iter()
            .map(|id| RecapPlayer {
                name: names.get(id).copied().unwrap_or_default().to_owned(),
                missions: missions.remove(id).unwrap_or_default(),
            })
            .collect(),
        steps: progress
            .replay()
            .into_iter()
            .map(|(victim, killer)| RecapStep {
                victim: places[&victim],
                killer: killer.map(|id| places[&id]),
            })
            .collect(),
    })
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
        winners: vec![],
        recap: None,
        soulmates_ended: Stage::load(&mut *db, game_id).await? != Stage::Playing,
    };
    let mut players: Vec<(i64, String)> =
        sqlx::query_as("SELECT id, name FROM players WHERE game_id = ?")
            .bind(game_id)
            .fetch_all(&mut *db)
            .await?;
    players.sort_by_cached_key(|(_, name)| name.to_lowercase());
    if !started {
        view.living = players.into_iter().map(|(_, name)| name).collect();
        return Ok(view);
    }

    let progress = Progress::load(&mut *db, game_id).await?;
    let names: HashMap<i64, &str> = players.iter().map(|(id, n)| (*id, n.as_str())).collect();
    let kills = progress.kills();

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
    view.winners = winners(&progress, players.iter().map(|(id, n)| (*id, n.as_str())));
    if progress.is_finished() {
        view.recap = Some(recap(db, game_id, &progress, &names).await?);
    }
    Ok(view)
}

/// What everybody may see of the scores of Soulmates.
#[derive(Serialize)]
pub struct SoulmatesBoard {
    name: String,
    stage: Stage,
    /// This and the number of steps are 0 before the reveal.
    teams: usize,
    steps: usize,
    revealed: usize,
    /// Those that were revealed, best first.
    places: Vec<PlaceView>,
    /// The names of each team in the finale, as long as their scores are secret.
    finalists: Vec<Vec<String>>,
    /// Only at the very end.
    guesses: Option<GuessesView>,
}

/// Who guessed whom. People are given by their place in the circle.
#[derive(Serialize)]
struct GuessesView {
    /// Soulmates stand next to each other.
    circle: Vec<String>,
    pairs: Vec<GuessesPair>,
    /// One for every team.
    forms: Vec<GuessesForm>,
}

#[derive(Serialize)]
struct GuessesPair {
    people: Vec<usize>,
    found: bool,
}

#[derive(Serialize)]
struct GuessesForm {
    people: Vec<usize>,
    guessed: Vec<usize>,
}

fn guesses_view(scoring: &Scoring) -> GuessesView {
    let everybody: Vec<&Person> = scoring.pairs.iter().flat_map(|p| &p.people).collect();
    let spots = |wanted: &dyn Fn(i64) -> bool| -> Vec<usize> {
        let people = everybody.iter().enumerate();
        people
            .filter(|(_, person)| wanted(person.card_id))
            .map(|(spot, _)| spot)
            .collect()
    };
    let spots_of = |people: &[Person]| spots(&|id| people.iter().any(|p| p.card_id == id));
    GuessesView {
        circle: everybody.iter().map(|person| person.name.clone()).collect(),
        pairs: scoring
            .pairs
            .iter()
            .map(|pair| GuessesPair {
                people: spots_of(&pair.people),
                found: pair.found,
            })
            .collect(),
        forms: scoring
            .teams
            .iter()
            .map(|team| GuessesForm {
                people: spots_of(&team.people),
                guessed: spots(&|id| team.guessed.as_ref().is_some_and(|c| c.contains(&id))),
            })
            .collect(),
    }
}

pub async fn soulmates_board_view(
    db: &mut SqliteConnection,
    game_id: i64,
) -> ApiResult<SoulmatesBoard> {
    let name = sqlx::query_scalar("SELECT name FROM games WHERE id = ?")
        .bind(game_id)
        .fetch_one(&mut *db)
        .await?;
    let scoring = Scoring::load(db, game_id).await?;
    let mut view = SoulmatesBoard {
        name,
        stage: scoring.stage,
        teams: 0,
        steps: 0,
        revealed: 0,
        places: vec![],
        finalists: vec![],
        guesses: None,
    };
    if scoring.stage != Stage::Revealing {
        return Ok(view);
    }
    let places = scoring.places();
    let shown = reveal(&places, scoring.revealed);
    view.teams = scoring.teams.len();
    view.steps = reveal_steps(&places);
    view.revealed = scoring.revealed;
    view.places = place_views(&scoring, shown.places);
    view.finalists = shown
        .finalists
        .iter()
        .map(|&index| names_of(&scoring.teams[index]))
        .collect();
    view.guesses = shown.guesses.then(|| guesses_view(&scoring));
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
