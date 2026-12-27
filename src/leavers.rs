//! Whoever's account is switched off or deleted in kernoid, or who is no longer a nurse or doctor there, loses their
//! security key here too. kernoid does not tell: it ends the login of someone it switches off, and says so only to where
//! they are logged in at that moment; of a role it says nothing. So the Sanatorium asks, again and again, about everyone
//! who has a key: as a service account that may read who there is, and nothing else.
//!
//! Only a clear answer ends a key. While kernoid is down or answers strangely, the keys stay: an outage is what they are for.

use std::{
    collections::HashSet,
    error::Error,
    time::{Duration, Instant},
};

use kernoid_auth::{
    outbound::{self, Reach},
    provider,
    relying::Settings,
};
use kernoid_http::{Client, Response};
use serde::{Deserialize, de::DeserializeOwned};
use sqlx::PgPool;

use crate::roles::Role;

/// The largest answer taken from kernoid.
const LARGEST: usize = 1024 * 1024;
/// More pages of role holders than this, and something is wrong.
const PAGES: usize = 100;

/// The service account, as in the configuration.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Directory {
    pub client_id: String,
    pub client_secret: String,
    /// The Sanatorium's project in kernoid, whose roles say who is a nurse or doctor.
    pub project: String,
    #[serde(default = "default_every_seconds")]
    pub every_seconds: u64,
}

fn default_every_seconds() -> u64 {
    30
}

type Failed = Box<dyn Error + Send + Sync>;

#[derive(Deserialize)]
struct Granted {
    access_token: String,
    expires_in: u64,
}

#[derive(Deserialize)]
struct Account {
    id: String,
    active: bool,
}

/// One page of who holds which role of the project.
#[derive(Deserialize)]
struct Holders {
    items: Vec<Holder>,
    next: Option<String>,
}

#[derive(Deserialize)]
struct Holder {
    role: String,
    principal_kind: String,
    principal_id: String,
}

#[derive(Deserialize)]
struct Group {
    id: String,
    members: Vec<String>,
}

pub struct Leavers {
    issuer: String,
    allow_private: bool,
    directory: Directory,
    client: Client,
    db: PgPool,
    /// What the service account shows, and until when.
    token: Option<(String, Instant)>,
}

impl Leavers {
    pub fn new(login: &Settings, directory: Directory, db: PgPool) -> Leavers {
        let reach = Reach { allow_private: login.allow_private, trust_proxy: login.trust_proxy };
        Leavers {
            issuer: login.issuer.trim_end_matches('/').into(),
            allow_private: login.allow_private,
            directory,
            client: outbound::client_without_redirects(reach),
            db,
            token: None,
        }
    }

    /// Asks for ever.
    pub async fn watch(mut self) {
        let mut every = tokio::time::interval(Duration::from_secs(self.directory.every_seconds.max(1)));
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut fine = true;
        loop {
            every.tick().await;
            let round = self.round().await;
            match &round {
                Ok(()) if !fine => tracing::info!("kernoid says again whose account is switched off"),
                Err(error) if fine => {
                    tracing::warn!(%error, "kernoid does not say whose account is switched off, so all security keys stay");
                }
                _ => {}
            }
            fine = round.is_ok();
        }
    }

    /// Asks about everyone with a key, once. What goes wrong with one of them does not keep the others from being asked
    /// about.
    pub async fn round(&mut self) -> Result<(), Failed> {
        let keys: Vec<(i64, String)> =
            sqlx::query_as("SELECT id, subject FROM security_keys WHERE until IS NULL ORDER BY id")
                .fetch_all(&self.db)
                .await?;
        if keys.is_empty() {
            return Ok(());
        }
        // Asked after the keys are read: whoever added one of them had their role before.
        let (clinical, mut wrong) = match self.clinical().await {
            Ok(clinical) => (Some(clinical), None),
            Err(error) => (None, Some(error)),
        };
        for (key, subject) in keys {
            match self.left(&subject).await {
                Ok(true) => self.end(key, &subject, "the account is switched off").await?,
                Ok(false) if clinical.as_ref().is_some_and(|clinical| !clinical.contains(&subject)) => {
                    self.end(key, &subject, "no longer a nurse or doctor").await?;
                }
                Ok(false) => {}
                Err(error) => wrong = Some(error),
            }
        }
        wrong.map_or(Ok(()), Err)
    }

    /// This key alone: its holder may be back, with a new one.
    async fn end(&self, key: i64, subject: &str, why: &str) -> Result<(), Failed> {
        sqlx::query("UPDATE security_keys SET until = now() WHERE id = $1 AND until IS NULL")
            .bind(key)
            .execute(&self.db)
            .await?;
        tracing::info!(subject, why, "a security key has ended");
        Ok(())
    }

    /// The accounts that are a nurse or doctor now, by themselves or through a group.
    async fn clinical(&mut self) -> Result<HashSet<String>, Failed> {
        let holders = format!("/v1/projects/{}/authorizations?limit=500", plain(&self.directory.project)?);
        let (mut accounts, mut groups) = (HashSet::new(), HashSet::new());
        let mut path = holders.clone();
        for _ in 0..PAGES {
            let page: Holders = self.ask(&path).await?.ok_or("kernoid does not know the Sanatorium's project")?;
            for holder in page.items {
                if holder.role != Role::Nurse.key() && holder.role != Role::Doctor.key() {
                    continue;
                }
                match holder.principal_kind.as_str() {
                    "account" => accounts.insert(holder.principal_id),
                    "group" => groups.insert(holder.principal_id),
                    _ => return Err("a role is held by something unknown".into()),
                };
            }
            let Some(next) = page.next else {
                for id in groups {
                    let path = format!("/v1/groups/{}", plain(&id)?);
                    let group: Group = self.ask(&path).await?.ok_or("a group with a role is missing")?;
                    if group.id != id {
                        return Err("kernoid answered about another group".into());
                    }
                    accounts.extend(group.members);
                }
                // A house without any: far more likely the wrong project, or a kernoid that lost them.
                return if accounts.is_empty() {
                    Err("kernoid names no nurse and no doctor at all".into())
                } else {
                    Ok(accounts)
                };
            };
            path = format!("{holders}&cursor={}", plain(&next)?);
        }
        Err("the list of role holders does not end".into())
    }

    /// Whether the account is switched off, or gone.
    async fn left(&mut self, subject: &str) -> Result<bool, Failed> {
        if let Some(account) = self.account(subject).await? {
            return Ok(!account.active);
        }
        // Gone; or this is not the kernoid it was. One that knows the service account is.
        let own = self.directory.client_id.clone();
        match self.account(&own).await? {
            Some(_) => Ok(true),
            None => Err("kernoid does not know the Sanatorium's own service account".into()),
        }
    }

    /// `None` if there is no such account.
    async fn account(&mut self, id: &str) -> Result<Option<Account>, Failed> {
        let account: Option<Account> = self.ask(&format!("/v1/accounts/{}", plain(id)?)).await?;
        if account.as_ref().is_some_and(|account| account.id != id) {
            return Err("kernoid answered about someone else".into());
        }
        Ok(account)
    }

    /// Asks kernoid as the service account. `None` is its `404`.
    async fn ask<T: DeserializeOwned>(&mut self, path: &str) -> Result<Option<T>, Failed> {
        let token = self.token().await?;
        let answer = self.client.get(format!("{}{path}", self.issuer)).bearer_auth(token).send().await?;
        match answer.status().as_u16() {
            200 => Ok(Some(answer.json(LARGEST).await?)),
            404 => Ok(None),
            status => {
                if status == 401 {
                    self.token = None;
                }
                Err(format!("asked about {path}, kernoid answered {status}").into())
            }
        }
    }

    async fn token(&mut self) -> Result<String, Failed> {
        if let Some((token, until)) = &self.token
            && Instant::now() < *until
        {
            return Ok(token.clone());
        }
        let metadata = provider::discover(&self.client, &self.issuer, self.allow_private).await?;
        let answer: Response = self
            .client
            .post(metadata.token_endpoint)
            .basic_auth(&self.directory.client_id, &self.directory.client_secret)
            .form(&[("grant_type", "client_credentials"), ("scope", "urn:kernoid:admin")])
            .send()
            .await?;
        if !answer.status().is_success() {
            return Err(format!("the service account got no token: {}", answer.status().as_u16()).into());
        }
        let granted: Granted = answer.json(LARGEST).await?;
        // Not to its last second.
        let until = Instant::now() + Duration::from_secs(granted.expires_in / 2);
        self.token = Some((granted.access_token.clone(), until));
        Ok(granted.access_token)
    }
}

/// What kernoid gave goes into an address only if it cannot change what is asked.
fn plain(text: &str) -> Result<&str, Failed> {
    let fine = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte));
    fine.then_some(text).ok_or_else(|| "kernoid named something strange".into())
}
