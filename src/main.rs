use std::{error::Error, path::Path, sync::Arc, time::Duration};

use kernoid_auth::sessions::{self, DbSessions, kernoid_db::Db};
use sanatorium::{config::Config, web};
use tokio::signal::unix::{SignalKind, signal};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let path = std::env::args_os().nth(1).ok_or("usage: sanatorium <configuration file>")?;
    let config = Config::load(Path::new(&path))?;
    let parts = config.parts()?;

    let pool = sqlx::PgPool::connect(&config.database_url).await?;
    let db = Db::from(pool.clone());
    sessions::migrate(&db).await?;
    let sessions = Arc::new(DbSessions::new(db));
    tokio::spawn(forget_ended_sessions(sessions.clone()));

    let app = web::app(config.login, sessions, config.edition, parts, Some(pool))?;
    let listener = tokio::net::TcpListener::bind(config.listen).await?;
    tracing::info!(address = %config.listen, edition = config.edition.name(), "the Sanatorium is open");
    let mut terminate = signal(SignalKind::terminate())?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = terminate.recv() => {}
            }
        })
        .await?;
    Ok(())
}

async fn forget_ended_sessions(sessions: Arc<DbSessions>) {
    let mut hourly = tokio::time::interval(Duration::from_secs(60 * 60));
    loop {
        hourly.tick().await;
        if let Err(error) = sessions.clean_up().await {
            tracing::warn!(%error, "ended sessions could not be removed");
        }
    }
}
