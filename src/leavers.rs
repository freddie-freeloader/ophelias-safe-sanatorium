//! Whoever's account is switched off or deleted in kernoid, or who is no longer a nurse or doctor there, loses their
//! security key here too; and a login ends once it has a role that was taken away. kernoid does not tell: it ends the
//! login of someone it switches off, and says so only to where they are logged in at that moment; of a role it says
//! nothing. So the Sanatorium asks, again and again, about everyone who has a key or is logged in: as a service account
//! that may read who there is, and nothing else.
//!
//! Only a clear answer ends anything. While kernoid is down or answers strangely, keys and logins stay: an outage is what
//! the keys are for.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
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
    /// The Sanatorium's project in kernoid, with its roles.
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

/// The accounts with each role; all roles are in it.
type Roles = BTreeMap<Role, HashSet<String>>;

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
                Ok(()) if !fine => tracing::info!("kernoid says again who is still there"),
                Err(error) if fine => {
                    tracing::warn!(%error, "kernoid does not say clearly who is still there, so keys and logins stay");
                }
                _ => {}
            }
            fine = round.is_ok();
        }
    }

    /// Asks about everyone with a key or a login, once. What goes wrong with one of them does not keep the others from
    /// being asked about.
    pub async fn round(&mut self) -> Result<(), Failed> {
        let keys: Vec<(i64, String)> =
            sqlx::query_as("SELECT id, subject FROM security_keys WHERE until IS NULL ORDER BY id")
                .fetch_all(&self.db)
                .await?;
        // kernoid-auth's table: it keeps the roles as they were at the login.
        let logins: Vec<(Vec<u8>, String, Vec<String>)> = sqlx::query_as(
            "SELECT id_hash, subject, ARRAY(SELECT jsonb_array_elements_text(principal::jsonb -> 'roles'))
             FROM kernoid_auth_sessions WHERE expires_at > now()",
        )
        .fetch_all(&self.db)
        .await?;
        if keys.is_empty() && logins.is_empty() {
            return Ok(());
        }
        // Asked after keys and logins are read: whoever has one of them had their role before.
        let (holders, mut wrong) = match self.holders().await {
            Ok(holders) => (Some(holders), None),
            Err(error) => (None, Some(error)),
        };
        if let Some(holders) = &holders {
            for (login, subject, roles) in logins {
                let had = Role::known(&roles.into_iter().collect());
                if had.iter().any(|role| !holders[role].contains(&subject)) {
                    self.log_out(&login, &subject).await?;
                }
            }
        }
        for (key, subject) in keys {
            let clinical =
                |holders: &Roles| [Role::Nurse, Role::Doctor].iter().any(|it| holders[it].contains(&subject));
            match self.left(&subject).await {
                Ok(true) => self.end(key, &subject, "the account is switched off").await?,
                Ok(false) if holders.as_ref().is_some_and(|holders| !clinical(holders)) => {
                    self.end(key, &subject, "no longer a nurse or doctor").await?;
                }
                Ok(false) => {}
                Err(error) => wrong = Some(error),
            }
        }
        wrong.map_or(Ok(()), Err)
    }

    /// This login alone. Whoever still has a role logs in again, and has the roles of now.
    async fn log_out(&self, login: &[u8], subject: &str) -> Result<(), Failed> {
        sqlx::query("DELETE FROM kernoid_auth_sessions WHERE id_hash = $1").bind(login).execute(&self.db).await?;
        tracing::info!(subject, "a login has ended, because a role was taken away");
        Ok(())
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

    /// Who has which role now, by themselves or through a group.
    async fn holders(&mut self) -> Result<Roles, Failed> {
        let list = format!("/v1/projects/{}/authorizations?limit=500", plain(&self.directory.project)?);
        let mut holders: Roles = Role::ALL.into_iter().map(|role| (role, HashSet::new())).collect();
        let mut groups: BTreeMap<String, BTreeSet<Role>> = BTreeMap::new();
        let mut path = list.clone();
        for _ in 0..PAGES {
            let page: Holders = self.ask(&path).await?.ok_or("kernoid does not know the Sanatorium's project")?;
            for holder in page.items {
                let Some(role) = Role::ALL.into_iter().find(|role| role.key() == holder.role) else { continue };
                match holder.principal_kind.as_str() {
                    "account" => holders.entry(role).or_default().insert(holder.principal_id),
                    "group" => groups.entry(holder.principal_id).or_default().insert(role),
                    _ => return Err("a role is held by something unknown".into()),
                };
            }
            if let Some(next) = page.next {
                path = format!("{list}&cursor={}", plain(&next)?);
                continue;
            }
            for (id, roles) in groups {
                let group: Group =
                    self.ask(&format!("/v1/groups/{}", plain(&id)?)).await?.ok_or("a group with a role is missing")?;
                if group.id != id {
                    return Err("kernoid answered about another group".into());
                }
                for role in roles {
                    holders.entry(role).or_default().extend(group.members.iter().cloned());
                }
            }
            // A house without any: far more likely the wrong project, or a kernoid that lost them.
            if holders[&Role::Nurse].is_empty() && holders[&Role::Doctor].is_empty() {
                return Err("kernoid names no nurse and no doctor at all".into());
            }
            return Ok(holders);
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
