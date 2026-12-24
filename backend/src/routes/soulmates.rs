//! Soulmates: codewords, the draw and its cards. Only for helpers, except that
//! the organiser decides who they are.

use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::Response,
};
use rand::seq::IndexedRandom;
use serde::Deserialize;
use sqlx::SqliteConnection;

use super::{
    game::{Reopen, pdf_response},
    require_soulmates_undrawn,
};
use crate::{
    AppState,
    auth::Viewer,
    error::{ApiError, ApiResult},
    input,
    pdf::{self, SoulmateCard},
    soulmates::{self, HeldCard, Pair},
    visibility::soulmates_drawn,
};

/// One for every pair in the largest game, and as many spares.
const MAX_CODEWORDS: usize = 200;

#[derive(Deserialize)]
pub struct PlayerChange {
    helps: Option<bool>,
    absent: Option<bool>,
}

/// Changes who helps, or who is absent. Neither counts as a player in the draw.
pub async fn update_player(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
    Json(body): Json<PlayerChange>,
) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    if let Some(helps) = body.helps {
        viewer.require_organiser()?;
        // A helper sees who belongs together, so afterwards it is too late.
        require_soulmates_undrawn(&mut tx, viewer.game_id).await?;
        let updated = sqlx::query(
            "UPDATE players SET helps_soulmates = ?, soulmates_absent = 0
             WHERE id = ? AND game_id = ? AND is_moderator",
        )
        .bind(helps)
        .bind(id)
        .bind(viewer.game_id)
        .execute(&mut *tx)
        .await?;
        if updated.rows_affected() == 0 {
            return Err(ApiError::NOT_FOUND);
        }
    }
    if let Some(absent) = body.absent {
        viewer.require_helper()?;
        let updated = sqlx::query(
            "UPDATE players SET soulmates_absent = ?
             WHERE id = ? AND game_id = ? AND NOT helps_soulmates",
        )
        .bind(absent)
        .bind(id)
        .bind(viewer.game_id)
        .execute(&mut *tx)
        .await?;
        if updated.rows_affected() == 0 {
            return Err(ApiError::NOT_FOUND);
        }
        if !absent {
            // They play with their own card again, so nobody has to stand in.
            sqlx::query(
                "UPDATE soulmate_cards SET stand_in_id = NULL WHERE holder_id = ? AND replaced = 0",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Codeword {
    word: String,
}

pub async fn add_codeword(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<Codeword>,
) -> ApiResult<StatusCode> {
    viewer.require_helper()?;
    let word = input::codeword(&body.word)?;

    let mut tx = state.db.begin().await?;
    require_soulmates_undrawn(&mut tx, viewer.game_id).await?;
    let existing: Vec<String> = sqlx::query_scalar("SELECT word FROM codewords WHERE game_id = ?")
        .bind(viewer.game_id)
        .fetch_all(&mut *tx)
        .await?;
    // Compared here because SQLite only ignores case for ASCII letters.
    let wanted = word.to_lowercase();
    if existing.iter().any(|word| word.to_lowercase() == wanted) {
        return Err(ApiError::conflict("codeword_taken"));
    }
    if existing.len() >= MAX_CODEWORDS {
        return Err(ApiError::conflict("too_many_codewords"));
    }
    sqlx::query("INSERT INTO codewords (game_id, word) VALUES (?, ?)")
        .bind(viewer.game_id)
        .bind(word)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::CREATED)
}

/// Takes the codeword as the helper saw it. SQLite gives the id of a deleted one
/// to the next, so an outdated screen could delete the wrong codeword.
pub async fn delete_codeword(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
    Json(seen): Json<Codeword>,
) -> ApiResult<StatusCode> {
    viewer.require_helper()?;
    let mut tx = state.db.begin().await?;
    require_soulmates_undrawn(&mut tx, viewer.game_id).await?;
    let deleted = sqlx::query("DELETE FROM codewords WHERE id = ? AND game_id = ? AND word = ?")
        .bind(id)
        .bind(viewer.game_id)
        .bind(seen.word)
        .execute(&mut *tx)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(ApiError::NOT_FOUND);
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Pairs up the players and makes two cards for every codeword. Codewords that
/// are left over become spare pairs.
pub async fn draw(State(state): State<AppState>, viewer: Viewer) -> ApiResult<StatusCode> {
    viewer.require_helper()?;
    let mut tx = state.db.begin().await?;
    require_soulmates_undrawn(&mut tx, viewer.game_id).await?;
    let players = players_present(&mut tx, viewer.game_id).await?;
    let codewords: Vec<i64> = sqlx::query_scalar("SELECT id FROM codewords WHERE game_id = ?")
        .bind(viewer.game_id)
        .fetch_all(&mut *tx)
        .await?;
    let pairs = soulmates::draw(&players, &codewords, &mut rand::rng())
        .ok_or(ApiError::conflict("soulmates_not_ready"))?;

    let codes = soulmates::unique_codes(2 * codewords.len(), &mut rand::rng());
    for (codeword_id, codes) in codewords.iter().zip(codes.as_chunks::<2>().0) {
        for code in codes {
            sqlx::query("INSERT INTO soulmate_cards (game_id, codeword_id, code) VALUES (?, ?, ?)")
                .bind(viewer.game_id)
                .bind(codeword_id)
                .bind(code)
                .execute(&mut *tx)
                .await?;
        }
    }
    hand_out(&mut tx, &pairs).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Everybody who needs a soulmate now.
async fn players_present(db: &mut SqliteConnection, game_id: i64) -> ApiResult<Vec<i64>> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM players
         WHERE game_id = ? AND NOT helps_soulmates AND NOT soulmates_absent",
    )
    .bind(game_id)
    .fetch_all(db)
    .await?)
}

/// Gives both players of each pair one of the two cards with their codeword.
async fn hand_out(db: &mut SqliteConnection, pairs: &[Pair]) -> ApiResult<()> {
    for pair in pairs {
        for player in pair.players {
            give_card(&mut *db, player, pair.codeword_id).await?;
        }
    }
    Ok(())
}

/// Gives a player one of the unused cards with this codeword.
async fn give_card(db: &mut SqliteConnection, player_id: i64, codeword_id: i64) -> ApiResult<()> {
    sqlx::query(
        "UPDATE soulmate_cards SET holder_id = ? WHERE id =
         (SELECT id FROM soulmate_cards WHERE codeword_id = ? AND holder_id IS NULL LIMIT 1)",
    )
    .bind(player_id)
    .bind(codeword_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Discards all cards. Codewords stay, and so does who is absent.
pub async fn undo(
    State(state): State<AppState>,
    viewer: Viewer,
    Json(body): Json<Reopen>,
) -> ApiResult<StatusCode> {
    viewer.require_helper()?;
    let mut tx = state.db.begin().await?;
    require_drawn(&mut tx, viewer.game_id).await?;
    body.check(&mut tx, viewer.game_id).await?;
    sqlx::query("DELETE FROM soulmate_cards WHERE game_id = ?")
        .bind(viewer.game_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn require_drawn(db: &mut SqliteConnection, game_id: i64) -> ApiResult<()> {
    if soulmates_drawn(db, game_id).await? {
        Ok(())
    } else {
        Err(ApiError::conflict("soulmates_not_drawn"))
    }
}

/// Gives spare pairs to players without a soulmate, as far as possible.
/// With an odd number of them, one is left over, who has a card if possible.
pub async fn replace(State(state): State<AppState>, viewer: Viewer) -> ApiResult<StatusCode> {
    viewer.require_helper()?;
    let mut tx = state.db.begin().await?;
    require_drawn(&mut tx, viewer.game_id).await?;
    let cards = held_cards(&mut tx, viewer.game_id).await?;
    let alone = players_alone(&mut tx, viewer.game_id, &cards).await?;
    if alone.len() < 2 {
        return Err(ApiError::conflict("nobody_to_pair"));
    }
    let spares = spare_pairs(&mut tx, viewer.game_id).await?;

    let pairs = soulmates::pair_up_alone(&alone, &cards, &spares, &mut rand::rng());
    for player in pairs.iter().flat_map(|pair| pair.players) {
        sqlx::query("UPDATE soulmate_cards SET replaced = 1 WHERE holder_id = ?")
            .bind(player)
            .execute(&mut *tx)
            .await?;
    }
    hand_out(&mut tx, &pairs).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn held_cards(db: &mut SqliteConnection, game_id: i64) -> ApiResult<Vec<HeldCard>> {
    let cards: Vec<(i64, i64, bool)> = sqlx::query_as(
        "SELECT codeword_id, holder_id, replaced FROM soulmate_cards
         WHERE game_id = ? AND holder_id IS NOT NULL",
    )
    .bind(game_id)
    .fetch_all(db)
    .await?;
    Ok(cards
        .into_iter()
        .map(|(codeword_id, holder_id, replaced)| HeldCard {
            codeword_id,
            holder_id,
            replaced,
        })
        .collect())
}

/// Players who are present, but have no soulmate and nobody who stands in.
async fn players_alone(
    db: &mut SqliteConnection,
    game_id: i64,
    cards: &[HeldCard],
) -> ApiResult<Vec<i64>> {
    let present = players_present(&mut *db, game_id).await?;
    let stand_ins: Vec<i64> = sqlx::query_scalar(
        "SELECT codeword_id FROM soulmate_cards WHERE game_id = ? AND stand_in_id IS NOT NULL",
    )
    .bind(game_id)
    .fetch_all(db)
    .await?;
    let stand_ins: HashSet<i64> = stand_ins.into_iter().collect();
    Ok(soulmates::without_soulmate(&present, cards, &stand_ins))
}

/// Codewords of which nobody has a card yet. Fails if there are none left.
async fn spare_pairs(db: &mut SqliteConnection, game_id: i64) -> ApiResult<Vec<i64>> {
    let spares: Vec<i64> = sqlx::query_scalar(
        "SELECT codeword_id FROM soulmate_cards WHERE game_id = ?
         GROUP BY codeword_id HAVING COUNT(holder_id) = 0",
    )
    .bind(game_id)
    .fetch_all(db)
    .await?;
    if spares.is_empty() {
        return Err(ApiError::conflict("no_spare_pair_left"));
    }
    Ok(spares)
}

/// Makes the viewer the soulmate of a player who has none, with the other card
/// of their codeword. A player without a card gets half of a spare pair first.
pub async fn stand_in(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    viewer.require_helper()?;
    let mut tx = state.db.begin().await?;
    require_drawn(&mut tx, viewer.game_id).await?;
    let cards = held_cards(&mut tx, viewer.game_id).await?;
    let alone = players_alone(&mut tx, viewer.game_id, &cards).await?;
    if !alone.contains(&id) {
        return Err(ApiError::conflict("not_alone"));
    }
    let own = cards
        .iter()
        .find(|card| card.holder_id == id && !card.replaced);
    let codeword_id = if let Some(card) = own {
        card.codeword_id
    } else {
        let spares = spare_pairs(&mut tx, viewer.game_id).await?;
        let codeword_id = *spares.choose(&mut rand::rng()).expect("there is a spare");
        give_card(&mut tx, id, codeword_id).await?;
        codeword_id
    };
    sqlx::query(
        "UPDATE soulmate_cards SET stand_in_id = ? WHERE codeword_id = ? AND holder_id IS NOT ?",
    )
    .bind(viewer.id)
    .bind(codeword_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The helper stops, so this player has no soulmate again. Any helper can do
/// this, also for another one.
pub async fn stop_standing_in(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    viewer.require_helper()?;
    let stopped = sqlx::query(
        "UPDATE soulmate_cards SET stand_in_id = NULL
         WHERE game_id = ?1 AND stand_in_id IS NOT NULL AND codeword_id =
         (SELECT codeword_id FROM soulmate_cards
          WHERE game_id = ?1 AND holder_id = ?2 AND replaced = 0)",
    )
    .bind(viewer.game_id)
    .bind(id)
    .execute(&state.db)
    .await?;
    if stopped.rows_affected() == 0 {
        return Err(ApiError::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// All cards, spares included, sorted by code so that their order says nothing
/// about who belongs together.
pub async fn cards_pdf(State(state): State<AppState>, viewer: Viewer) -> ApiResult<Response> {
    viewer.require_helper()?;
    let turn = state
        .pdf_turn
        .acquire_owned()
        .await
        .map_err(anyhow::Error::from)?;
    let mut tx = state.db.begin().await?;
    require_drawn(&mut tx, viewer.game_id).await?;
    let cards: Vec<SoulmateCard> = sqlx::query_as(
        "SELECT c.code, w.word AS codeword FROM soulmate_cards c
         JOIN codewords w ON w.id = c.codeword_id
         WHERE c.game_id = ? ORDER BY c.code",
    )
    .bind(viewer.game_id)
    .fetch_all(&mut *tx)
    .await?;
    drop(tx);
    pdf_response(turn, "soulmateskaarten.pdf", move || {
        pdf::render_soulmates(&cards)
    })
    .await
}
