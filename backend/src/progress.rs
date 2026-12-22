//! How far a started game has come: the drawn circle and who is out.

use std::collections::HashSet;

use sqlx::SqliteConnection;

use crate::{draft::Circle, error::ApiResult};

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
        .fetch_all(db)
        .await?;
        Ok(Self {
            circle: Circle::new(pairs),
            out: eliminations.iter().map(|e| e.victim_id).collect(),
            eliminations,
        })
    }

    pub fn contains(&self, player_id: i64) -> bool {
        self.circle.contains(player_id)
    }

    pub fn is_out(&self, player_id: i64) -> bool {
        self.out.contains(&player_id)
    }

    pub fn is_finished(&self) -> bool {
        self.circle.len() - self.out.len() <= 1
    }

    /// Whether a new report fits the earlier ones, see [`Circle::is_possible`].
    pub fn allows(&self, victim_id: i64, killer_id: Option<i64>) -> bool {
        let mut reports: Vec<_> = self
            .eliminations
            .iter()
            .map(|e| (e.victim_id, e.killer_id))
            .collect();
        reports.push((victim_id, killer_id));
        self.circle.is_possible(&reports)
    }

    /// See [`Circle::card_holder`].
    pub fn card_holder(&self, target_id: i64) -> Option<i64> {
        self.circle.card_holder(target_id, &self.out)
    }
}
