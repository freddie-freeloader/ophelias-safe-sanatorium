//! The configuration, one TOML file. It holds secrets: readable by the program's user alone.

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    net::SocketAddr,
    path::Path,
};

use kernoid_auth::relying::Settings;
use serde::Deserialize;

use crate::{
    leavers::Directory,
    parts::{Edition, Part},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub listen: SocketAddr,
    pub database_url: String,
    pub edition: Edition,
    /// In which the pages show times.
    #[serde(default = "default_time_zone")]
    pub time_zone: String,
    /// Where the staff computers' own program listens, on each of them (`staff-computer`).
    #[serde(default = "default_staff_computer_port")]
    pub staff_computer_port: u16,
    /// Single parts switched on or off, against the edition.
    #[serde(default)]
    parts: BTreeMap<Part, bool>,
    /// What kernoid gave the application.
    pub login: Settings,
    /// The service account that asks kernoid who is still there, and still a nurse or doctor. A house with wards needs it,
    /// because of the security keys.
    #[serde(default)]
    pub directory: Option<Directory>,
}

fn default_staff_computer_port() -> u16 {
    8182
}

fn default_time_zone() -> String {
    "Europe/Berlin".into()
}

impl Config {
    pub fn load(path: &Path) -> Result<Config, Box<dyn Error>> {
        let text = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        // The message alone: toml's full report quotes the line, which may hold a secret.
        Ok(toml::from_str(&text)
            .map_err(|error: toml::de::Error| format!("{}: {}", path.display(), error.message()))?)
    }

    pub fn parts(&self) -> Result<BTreeSet<Part>, String> {
        self.edition.with(&self.parts)
    }
}
