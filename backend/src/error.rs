//! API errors. Clients get a stable code; the frontend turns it into Dutch.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{1}")]
    Client(StatusCode, &'static str),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl ApiError {
    pub const UNAUTHORIZED: Self = Self::Client(StatusCode::UNAUTHORIZED, "invalid_link");
    pub const LOGGED_OUT: Self = Self::Client(StatusCode::UNAUTHORIZED, "logged_out");
    pub const FORBIDDEN: Self = Self::Client(StatusCode::FORBIDDEN, "organiser_only");
    pub const HELPERS_ONLY: Self = Self::Client(StatusCode::FORBIDDEN, "helpers_only");
    /// Also used for missions the viewer may not know about.
    pub const NOT_FOUND: Self = Self::Client(StatusCode::NOT_FOUND, "not_found");

    pub const fn invalid(code: &'static str) -> Self {
        Self::Client(StatusCode::UNPROCESSABLE_ENTITY, code)
    }

    pub const fn conflict(code: &'static str) -> Self {
        Self::Client(StatusCode::CONFLICT, code)
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::Client(status, code) => (status, code),
            Self::Internal(error) => {
                tracing::error!("internal error: {error:#}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal")
            }
        };
        (status, Json(json!({ "error": code }))).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
