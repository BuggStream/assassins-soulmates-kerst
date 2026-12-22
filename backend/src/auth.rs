//! There are no accounts: the secret in a link identifies a moderator, or gives
//! read access to one dashboard. The admin logs in with a password.

use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};

use crate::{AppState, error::ApiError};

/// The moderator making the request.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Viewer {
    pub id: i64,
    pub game_id: i64,
    pub name: String,
    pub is_organiser: bool,
}

impl Viewer {
    pub fn require_organiser(&self) -> Result<(), ApiError> {
        if self.is_organiser {
            Ok(())
        } else {
            Err(ApiError::FORBIDDEN)
        }
    }
}

impl FromRequestParts<AppState> for Viewer {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        sqlx::query_as(
            "SELECT id, game_id, name, is_organiser FROM players
             WHERE token = ? AND is_moderator = 1",
        )
        .bind(bearer_token(parts)?)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::UNAUTHORIZED)
    }
}

/// The game whose dashboard is requested. Shown on a public screen, so this
/// secret opens nothing else.
pub struct DashboardGame(pub i64);

impl FromRequestParts<AppState> for DashboardGame {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        sqlx::query_scalar("SELECT id FROM games WHERE dashboard_token = ?")
            .bind(bearer_token(parts)?)
            .fetch_optional(&state.db)
            .await?
            .map(Self)
            .ok_or(ApiError::UNAUTHORIZED)
    }
}

/// Somebody who logged in with the admin password.
pub struct Admin {
    pub token: String,
}

impl FromRequestParts<AppState> for Admin {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        bearer_token(parts)
            .ok()
            .filter(|token| state.admin_gate.is_logged_in(token))
            .map(|token| Self {
                token: token.to_owned(),
            })
            .ok_or(ApiError::LOGGED_OUT)
    }
}

fn bearer_token(parts: &Parts) -> Result<&str, ApiError> {
    parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(ApiError::UNAUTHORIZED)
}

/// 128 random bits from a cryptographically secure generator.
pub fn new_token() -> String {
    format!("{:032x}", rand::random::<u128>())
}
