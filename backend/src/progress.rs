//! How far a started game has come: the drawn circle, who is out and who won.

use std::collections::{HashMap, HashSet};

use sqlx::SqliteConnection;

use crate::{
    draft::{Circle, Report},
    error::{ApiError, ApiResult},
};

#[derive(sqlx::FromRow)]
pub struct Elimination {
    pub victim_id: i64,
    /// `None` when the player stopped without being killed.
    pub killer_id: Option<i64>,
}

pub struct Progress {
    circle: Circle,
    /// Oldest first.
    pub eliminations: Vec<Elimination>,
    out: HashSet<i64>,
    /// A moderator ended the game because time was up.
    pub ended: bool,
}

impl Progress {
    pub async fn load(db: &mut SqliteConnection, game_id: i64) -> ApiResult<Self> {
        let pairs: Vec<(i64, i64)> =
            sqlx::query_as("SELECT holder_id, target_id FROM assignments WHERE game_id = ?")
                .bind(game_id)
                .fetch_all(&mut *db)
                .await?;
        let eliminations: Vec<Elimination> = sqlx::query_as(
            "SELECT victim_id, killer_id FROM eliminations WHERE game_id = ? ORDER BY id",
        )
        .bind(game_id)
        .fetch_all(&mut *db)
        .await?;
        let ended = sqlx::query_scalar("SELECT ended FROM games WHERE id = ?")
            .bind(game_id)
            .fetch_one(db)
            .await?;
        Ok(Self {
            circle: Circle::new(pairs),
            out: eliminations.iter().map(|e| e.victim_id).collect(),
            eliminations,
            ended,
        })
    }

    pub fn contains(&self, player_id: i64) -> bool {
        self.circle.contains(player_id)
    }

    pub fn is_out(&self, player_id: i64) -> bool {
        self.out.contains(&player_id)
    }

    pub fn is_finished(&self) -> bool {
        self.ended || self.circle.len() - self.out.len() <= 1
    }

    /// What a finished game no longer allows.
    pub fn require_unfinished(&self) -> ApiResult<()> {
        if self.ended {
            Err(ApiError::conflict("game_ended"))
        } else if self.is_finished() {
            Err(ApiError::conflict("game_finished"))
        } else {
            Ok(())
        }
    }

    /// How many players each killer took out.
    pub fn kills(&self) -> HashMap<i64, usize> {
        let mut kills = HashMap::new();
        for killer in self.eliminations.iter().filter_map(|e| e.killer_id) {
            *kills.entry(killer).or_default() += 1;
        }
        kills
    }

    /// Who wins when time is up: of the players who are still in, those with the
    /// most kills. Empty when none of them has any.
    pub fn leaders(&self) -> HashSet<i64> {
        let mut kills = self.kills();
        kills.retain(|&player, _| !self.is_out(player));
        let most = kills.values().copied().max();
        kills.retain(|_, &mut count| Some(count) == most);
        kills.into_keys().collect()
    }

    /// Whether this player won: the last one left, or one of the leaders when
    /// time was up.
    pub fn is_winner(&self, player_id: i64) -> bool {
        if self.ended {
            self.leaders().contains(&player_id)
        } else {
            self.is_finished() && !self.is_out(player_id)
        }
    }

    fn reports(&self) -> Vec<Report> {
        self.eliminations
            .iter()
            .map(|e| (e.victim_id, e.killer_id))
            .collect()
    }

    /// Whether a new report fits the earlier ones, see [`Circle::possible_order`].
    pub fn allows(&self, victim_id: i64, killer_id: Option<i64>) -> bool {
        let mut reports = self.reports();
        reports.push((victim_id, killer_id));
        self.circle.possible_order(&reports).is_some()
    }

    /// See [`Circle::order`].
    pub fn hunting_order(&self) -> Vec<i64> {
        self.circle.order()
    }

    /// The eliminations in an order in which they can have happened, which is
    /// not always the order in which they were reported.
    pub fn replay(&self) -> Vec<Report> {
        // Every report was checked when it came in, so there is always one.
        self.circle
            .possible_order(&self.reports())
            .unwrap_or_default()
    }

    /// See [`Circle::card_holder`].
    pub fn card_holder(&self, target_id: i64) -> Option<i64> {
        self.circle.card_holder(target_id, &self.out)
    }
}
