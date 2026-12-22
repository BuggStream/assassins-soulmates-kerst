use std::{env, path::PathBuf};

use anyhow::{Context, ensure};
use kerst_backend::{AppState, open_database, routes};
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    let password = env::var("CREATE_PASSWORD").unwrap_or_default();
    ensure!(!password.is_empty(), "CREATE_PASSWORD must be set");
    let database = PathBuf::from(env::var("DATABASE_PATH").unwrap_or("kerst.db".into()));
    let static_dir = PathBuf::from(env::var("STATIC_DIR").unwrap_or("../frontend/build".into()));
    let port: u16 = env::var("PORT")
        .unwrap_or("8080".into())
        .parse()
        .context("PORT must be a port number")?;

    let db = open_database(&database)
        .await
        .with_context(|| format!("could not open database {}", database.display()))?;
    let app = routes::app(AppState::new(db.clone(), password), &static_dir);

    let listener = TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("listening on port {port}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    db.close().await;
    Ok(())
}

async fn shutdown() {
    let mut terminate = signal(SignalKind::terminate()).expect("can listen for SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminate.recv() => {}
    }
}
