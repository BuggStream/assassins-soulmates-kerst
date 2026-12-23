pub mod admin;
pub mod eliminations;
pub mod game;
pub mod games;
pub mod missions;
pub mod players;

use std::{path::Path, time::Duration};

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, StatusCode, header},
    routing::{delete, get, patch, post},
};
use sqlx::SqliteConnection;
use tower_http::{
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
};

use crate::{
    AppState,
    error::{ApiError, ApiResult},
};

/// Plenty for the largest request, a list of 200 names.
const MAX_BODY_BYTES: usize = 64 * 1024;
/// Drops clients that never finish their request. Long enough for a big PDF.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The API under `/api`, and the built frontend for every other path.
pub fn app(state: AppState, static_dir: &Path) -> Router {
    let spa = ServeDir::new(static_dir).fallback(ServeFile::new(static_dir.join("index.html")));
    let header = |name: HeaderName, value: &'static str| {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    };
    Router::new()
        .nest("/api", api().with_state(state))
        .fallback_service(spa)
        // Browsers check for a new version, so an update never mixes old and new files.
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ))
        // Links contain secrets: keep them out of referrers and search engines.
        .layer(header(header::REFERRER_POLICY, "no-referrer"))
        .layer(header(
            HeaderName::from_static("x-robots-tag"),
            "noindex, nofollow",
        ))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header(
            header::CONTENT_SECURITY_POLICY,
            "frame-ancestors 'none'",
        ))
}

fn api() -> Router<AppState> {
    Router::new()
        .route("/games", post(games::create))
        .route("/game", get(game::view).patch(game::rename))
        .route("/game/copy", post(games::copy))
        .route("/game/start", post(game::start))
        .route("/game/reopen", post(game::reopen))
        .route("/game/end", post(game::end).delete(game::resume))
        .route("/game/swap", post(game::swap))
        .route("/game/cards.pdf", get(game::cards_pdf))
        .route("/game/eliminations", post(eliminations::create))
        .route(
            "/game/eliminations/{victim_id}",
            delete(eliminations::delete),
        )
        .route("/dashboard", get(game::dashboard))
        .route("/players", post(players::create))
        .route("/players/import", post(players::import))
        .route(
            "/players/{id}",
            patch(players::update).delete(players::delete),
        )
        .route("/missions", post(missions::create))
        .route(
            "/missions/{id}",
            patch(missions::update).delete(missions::delete),
        )
        .route("/admin/session", post(admin::log_in).delete(admin::log_out))
        .route("/admin/games", get(admin::list))
        .route("/admin/games/{key}", get(admin::view).delete(admin::delete))
        .route("/admin/games/{key}/organiser", get(admin::organiser_link))
        .fallback(async || ApiError::NOT_FOUND)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

/// Players and missions are locked once the cards have been drawn.
async fn require_status(
    db: &mut SqliteConnection,
    game_id: i64,
    status: &str,
    otherwise: &'static str,
) -> ApiResult<()> {
    let current: String = sqlx::query_scalar("SELECT status FROM games WHERE id = ?")
        .bind(game_id)
        .fetch_one(db)
        .await?;
    if current == status {
        Ok(())
    } else {
        Err(ApiError::conflict(otherwise))
    }
}

async fn require_setup(db: &mut SqliteConnection, game_id: i64) -> ApiResult<()> {
    require_status(db, game_id, "setup", "already_started").await
}

async fn require_started(db: &mut SqliteConnection, game_id: i64) -> ApiResult<()> {
    require_status(db, game_id, "started", "not_started").await
}
