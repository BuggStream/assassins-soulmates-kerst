//! There are no accounts: the secret in a link identifies a moderator, or gives
//! read access to one dashboard. The admin logs in with a password.

use std::{
    convert::Infallible,
    net::{IpAddr, Ipv6Addr},
};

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

    /// Whether the viewer may rename or remove a player. Only the organiser may
    /// do that to moderators.
    pub fn may_edit(&self, is_moderator: bool) -> bool {
        self.is_organiser || !is_moderator
    }

    /// Whether the viewer may give or take a player's moderator role and share
    /// their link: the organiser everybody's, other moderators those of players
    /// they added.
    pub fn may_set_role(&self, added_by: Option<i64>) -> bool {
        self.is_organiser || added_by == Some(self.id)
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

/// Where a request comes from, to count wrong passwords per visitor. `None`
/// without a proxy in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visitor(pub Option<IpAddr>);

impl<S: Sync> FromRequestParts<S> for Visitor {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        // The last address is the one our own proxy saw. Visitors can make up
        // the ones before it.
        let address = parts
            .headers
            .get_all("x-forwarded-for")
            .iter()
            .next_back()
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.rsplit(',').next())
            .and_then(|value| value.trim().parse::<IpAddr>().ok());
        Ok(Self(address.map(|address| match address.to_canonical() {
            // One connection usually has a whole /64 network of these.
            IpAddr::V6(v6) => Ipv6Addr::from_bits(v6.to_bits() >> 64 << 64).into(),
            v4 => v4,
        })))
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
