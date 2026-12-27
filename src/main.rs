use std::{error::Error, path::Path, sync::Arc, time::Duration};

use kernoid_auth::sessions::{self, DbSessions, kernoid_db::Db};
use sanatorium::{MIGRATOR, computers, config::Config, house::House, leavers::Leavers, parts::Part, web};
use sqlx::PgPool;
use tokio::signal::unix::{SignalKind, signal};
use tracing_subscriber::EnvFilter;

const USAGE: &str = "usage: sanatorium serve <configuration>   the program itself
       sanatorium migrate                 makes or updates the tables
       sanatorium house <file>            writes wards, beds and who works there
       sanatorium computer <name> <ward> [tablet]
                                          a staff computer, new or with a new token: prints the token

All but serve work as the owner of the database, SANATORIUM_OWNER_URL.";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["serve", path] => serve(Config::load(Path::new(path))?).await,
        ["migrate"] => migrate(&owner().await?).await,
        ["house", path] => {
            let house: House = toml::from_str(&std::fs::read_to_string(path)?)?;
            Ok(house.write(&owner().await?).await?)
        }
        ["computer", name, ward] => computer(name, ward, false).await,
        ["computer", name, ward, "tablet"] => computer(name, ward, true).await,
        _ => Err(USAGE.into()),
    }
}

async fn owner() -> Result<PgPool, Box<dyn Error>> {
    let url = std::env::var("SANATORIUM_OWNER_URL").map_err(|_| USAGE)?;
    Ok(PgPool::connect(&url).await?)
}

async fn migrate(owner: &PgPool) -> Result<(), Box<dyn Error>> {
    MIGRATOR.run(owner).await?;
    sessions::migrate(&Db::from(owner.clone())).await?;
    sqlx::query("GRANT SELECT, INSERT, UPDATE, DELETE ON kernoid_auth_sessions TO sanatorium_app")
        .execute(owner)
        .await?;
    Ok(())
}

async fn computer(name: &str, ward: &str, tablet: bool) -> Result<(), Box<dyn Error>> {
    println!("{}", computers::add(&owner().await?, name, ward, tablet).await?);
    Ok(())
}

async fn serve(config: Config) -> Result<(), Box<dyn Error>> {
    let parts = config.parts()?;
    let zone = jiff::tz::TimeZone::get(&config.time_zone)?;
    let db = PgPool::connect(&config.database_url).await?;
    let sessions = Arc::new(DbSessions::new(Db::from(db.clone())));
    tokio::spawn(forget_ended_sessions(sessions.clone()));
    if parts.contains(&Part::Wards) {
        let directory = config.directory.ok_or("a house with wards needs [directory]: see dev/setup-directory.sh")?;
        tokio::spawn(Leavers::new(&config.login, directory, db.clone()).watch());
    }

    let app = web::app(config.login, sessions, config.edition, parts, zone, config.staff_computer_port, db)?;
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
