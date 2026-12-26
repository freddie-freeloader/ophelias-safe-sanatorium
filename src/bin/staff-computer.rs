//! The program on every staff computer and tablet: see `sanatorium::staff_computer`.

use std::error::Error;

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let path = std::env::args().nth(1).ok_or("usage: staff-computer <configuration>")?;
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{path}: {error}"))?;
    sanatorium::staff_computer::run(toml::from_str(&text)?).await
}
