//! Backend of the Christmas assassins setup app.

pub mod auth;
pub mod draft;
pub mod error;
pub mod gate;
pub mod input;
pub mod pdf;
pub mod progress;
pub mod routes;
pub mod scores;
pub mod soulmates;
pub mod visibility;

use std::{path::Path, sync::Arc, time::Duration};

use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use tokio::sync::Semaphore;

use crate::gate::{AdminGate, PasswordGate};

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub create_gate: Arc<PasswordGate>,
    pub admin_gate: Arc<AdminGate>,
    /// Making a PDF can take hundreds of megabytes, so only one at a time.
    pub pdf_turn: Arc<Semaphore>,
}

impl AppState {
    /// Without an admin password there is no admin panel.
    pub fn new(db: SqlitePool, create_password: String, admin_password: Option<String>) -> Self {
        Self {
            db,
            create_gate: Arc::new(PasswordGate::new(create_password)),
            admin_gate: Arc::new(AdminGate::new(admin_password)),
            pdf_turn: Arc::new(Semaphore::new(1)),
        }
    }
}

pub async fn open_database(path: &Path) -> anyhow::Result<SqlitePool> {
    connect(
        SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5)),
    )
    .await
}

pub async fn open_memory_database() -> anyhow::Result<SqlitePool> {
    connect(SqliteConnectOptions::new().in_memory(true)).await
}

/// One connection is plenty for a handful of moderators, and it makes every
/// transaction exclusive: nobody can add a mission halfway through a draft.
/// Handlers must therefore not use the pool while they hold a transaction.
async fn connect(options: SqliteConnectOptions) -> anyhow::Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(
            options
                .foreign_keys(true)
                // Large changes otherwise need a writable folder for temporary
                // files, which the container doesn't have.
                .pragma("temp_store", "MEMORY"),
        )
        .await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}
