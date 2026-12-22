//! Moderators have no accounts: the secret in their link identifies them.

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
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(ApiError::UNAUTHORIZED)?;
        sqlx::query_as(
            "SELECT id, game_id, name, is_organiser FROM players
             WHERE token = ? AND is_moderator = 1",
        )
        .bind(token)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::UNAUTHORIZED)
    }
}

/// 128 random bits from a cryptographically secure generator.
pub fn new_token() -> String {
    format!("{:032x}", rand::random::<u128>())
}
