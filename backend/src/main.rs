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
    let admin_password = env::var("ADMIN_PASSWORD").ok().filter(|p| !p.is_empty());
    ensure!(
        admin_password.as_ref() != Some(&password),
        "ADMIN_PASSWORD must differ from CREATE_PASSWORD"
    );
    let database = PathBuf::from(env::var("DATABASE_PATH").unwrap_or("kerst.db".into()));
    let static_dir = PathBuf::from(env::var("STATIC_DIR").unwrap_or("../frontend/build".into()));
    let port: u16 = env::var("PORT")
        .unwrap_or("8080".into())
        .parse()
        .context("PORT must be a port number")?;

    let db = open_database(&database)
        .await
        .with_context(|| format!("could not open database {}", database.display()))?;
    let state = AppState::new(db.clone(), password, admin_password);
    let app = routes::app(state, &static_dir);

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
