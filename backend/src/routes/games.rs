use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::{
    AppState,
    auth::new_token,
    error::{ApiError, ApiResult},
    input,
};

const MAX_FAILURES: usize = 10;
const FAILURE_WINDOW: Duration = Duration::from_secs(60);

/// Guards game creation with the shared password. The limit is global rather
/// than per address, because behind a proxy every request has the same one.
pub struct CreateGate {
    password: String,
    failures: Mutex<Vec<Instant>>,
}

impl CreateGate {
    pub fn new(password: String) -> Self {
        Self {
            password,
            failures: Mutex::default(),
        }
    }

    fn check(&self, attempt: &str) -> ApiResult<()> {
        let mut failures = self.failures.lock().expect("lock is never poisoned");
        failures.retain(|at| at.elapsed() < FAILURE_WINDOW);
        if failures.len() >= MAX_FAILURES {
            return Err(ApiError::Client(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_attempts",
            ));
        }
        if bool::from(self.password.as_bytes().ct_eq(attempt.as_bytes())) {
            return Ok(());
        }
        failures.push(Instant::now());
        Err(ApiError::Client(StatusCode::FORBIDDEN, "wrong_password"))
    }
}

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
    Json(body): Json<CreateGame>,
) -> ApiResult<(StatusCode, Json<CreatedGame>)> {
    state.create_gate.check(&body.password)?;
    let name = input::game_name(&body.name)?;
    let organiser = input::player_name(&body.organiser_name)?;
    let token = new_token();

    let mut tx = state.db.begin().await?;
    let game_id = sqlx::query("INSERT INTO games (name) VALUES (?)")
        .bind(name)
        .execute(&mut *tx)
        .await?
        .last_insert_rowid();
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
