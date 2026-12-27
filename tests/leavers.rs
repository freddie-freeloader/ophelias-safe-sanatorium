//! Switched off in kernoid, or no longer a nurse or doctor, and the security key ends: against a kernoid that is made up here, so that it can also be
//! down, wrong or confused. The real one is asked in e2e/outage.spec.js.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use jiff::{SignedDuration, Timestamp};
use kernoid_auth::sessions::{self, DbSessions, Session, Sessions};
use sanatorium::leavers::{Directory, Leavers};
use serde_json::json;
use sqlx::PgPool;

const OWN: &str = "the-sanatorium";
const ROLES: &str = "/v1/projects/the-project/authorizations";

#[derive(Clone, Default)]
struct Kernoid(Arc<Mutex<Inside>>);

#[derive(Default)]
struct Inside {
    /// What is answered to each path; to any other, that there is nothing.
    answers: HashMap<String, (u16, String)>,
    tokens: usize,
}

impl Kernoid {
    fn answers(&self, path: &str, status: u16, body: serde_json::Value) {
        self.0.lock().unwrap().answers.insert(path.into(), (status, body.to_string()));
    }

    fn says(&self, id: &str, status: u16, body: serde_json::Value) {
        self.answers(&format!("/v1/accounts/{id}"), status, body);
    }

    /// Who holds which role: (role, `account` or `group`, id).
    fn roles(&self, holders: &[(&str, &str, &str)]) {
        self.answers(ROLES, 200, page(holders, None));
    }

    fn group(&self, id: &str, members: &[&str]) {
        self.answers(&format!("/v1/groups/{id}"), 200, json!({"id": id, "name": "Nights", "members": members}));
    }

    fn knows(&self, id: &str, active: bool) {
        self.says(id, 200, json!({"id": id, "active": active, "display_name": "Someone"}));
    }

    fn forgets(&self, id: &str) {
        self.0.lock().unwrap().answers.remove(&format!("/v1/accounts/{id}"));
    }

    /// The tokens given before no longer count.
    fn forgets_tokens(&self) {
        self.0.lock().unwrap().tokens += 100;
    }
}

async fn token(State(kernoid): State<Kernoid>, headers: HeaderMap, body: String) -> Response {
    // the-sanatorium:secret
    let right = headers.get(header::AUTHORIZATION).is_some_and(|it| it == "Basic dGhlLXNhbmF0b3JpdW06c2VjcmV0");
    if !right || body != "grant_type=client_credentials&scope=urn%3Akernoid%3Aadmin" {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let mut inside = kernoid.0.lock().unwrap();
    inside.tokens += 1;
    Json(json!({"access_token": format!("token-{}", inside.tokens), "token_type": "Bearer", "expires_in": 900}))
        .into_response()
}

fn page(holders: &[(&str, &str, &str)], next: Option<&str>) -> serde_json::Value {
    let items: Vec<_> = holders
        .iter()
        .map(|(role, kind, id)| json!({"role": role, "principal_kind": kind, "principal_id": id, "tenant": "t"}))
        .collect();
    json!({"items": items, "next": next})
}

async fn read(State(kernoid): State<Kernoid>, headers: HeaderMap, uri: Uri) -> Response {
    let inside = kernoid.0.lock().unwrap();
    let newest = format!("Bearer token-{}", inside.tokens);
    if headers.get(header::AUTHORIZATION).is_none_or(|it| *it != *newest) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    // A further page is another answer.
    let path = match uri.query().and_then(|query| query.split_once("cursor=")) {
        Some((_, cursor)) => format!("{}?cursor={cursor}", uri.path()),
        None => uri.path().into(),
    };
    match inside.answers.get(&path) {
        Some((status, body)) => (StatusCode::from_u16(*status).unwrap(), body.clone()).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// A kernoid, and keys of nell, nico and dahlia, whom it knows.
async fn open(db: &PgPool) -> (Kernoid, Leavers) {
    sanatorium::MIGRATOR.run(db).await.unwrap();
    sessions::migrate(&db.clone().into()).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO wards (name) VALUES ('Moonflower');
         INSERT INTO computers (name, ward, tablet, token_hash) SELECT 'Desk', id, false, '' FROM wards;
         INSERT INTO security_keys (subject, name, roles, credential, receiving, computer)
             SELECT who, who, 'Nurse', who, '', id FROM computers, unnest(ARRAY['nell', 'nico', 'dahlia']) who;",
    )
    .execute(db)
    .await
    .unwrap();
    let kernoid = Kernoid::default();
    for id in [OWN, "nell", "nico", "dahlia"] {
        kernoid.knows(id, true);
    }
    kernoid.roles(&[("nurse", "account", "nell"), ("nurse", "account", "nico"), ("doctor", "account", "dahlia")]);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let issuer = format!("http://{}", listener.local_addr().unwrap());
    let metadata = json!({
        "issuer": issuer,
        "authorization_endpoint": format!("{issuer}/authorize"),
        "token_endpoint": format!("{issuer}/token"),
        "jwks_uri": format!("{issuer}/keys"),
    });
    let routes = Router::new()
        .route("/.well-known/openid-configuration", get(async move || Json(metadata)))
        .route("/token", post(token))
        .route("/v1/accounts/{id}", get(read))
        .route("/v1/projects/{id}/authorizations", get(read))
        .route("/v1/groups/{id}", get(read))
        .with_state(kernoid.clone());
    tokio::spawn(async move { axum::serve(listener, routes).await });
    (kernoid, leavers(&issuer, "secret", db))
}

fn leavers(issuer: &str, secret: &str, db: &PgPool) -> Leavers {
    let login =
        json!({"issuer": issuer, "client_id": "x", "redirect_uri": "http://x/auth/callback", "allow_private": true});
    let directory = Directory {
        client_id: OWN.into(),
        client_secret: secret.into(),
        project: "the-project".into(),
        every_seconds: 1,
    };
    Leavers::new(&serde_json::from_value(login).unwrap(), directory, db.clone())
}

async fn keys(db: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT subject FROM security_keys WHERE until IS NULL ORDER BY id").fetch_all(db).await.unwrap()
}

#[sqlx::test(migrations = false)]
async fn a_key_ends_with_the_account(db: PgPool) {
    let (kernoid, mut leavers) = open(&db).await;
    leavers.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nell", "nico", "dahlia"]);
    kernoid.knows("nell", false);
    kernoid.forgets("dahlia");
    leavers.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nico"]);

    // Switched on again, the old key does not come back. A new one stays.
    kernoid.knows("nell", true);
    leavers.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nico"]);
    sqlx::query(
        "INSERT INTO security_keys (subject, name, roles, credential, receiving, computer)
         SELECT 'nell', 'nell', 'Nurse', 'new', '', id FROM computers",
    )
    .execute(&db)
    .await
    .unwrap();
    leavers.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nico", "nell"]);
}

#[sqlx::test(migrations = false)]
async fn only_a_clear_answer_ends_a_key(db: PgPool) {
    let (kernoid, mut leavers) = open(&db).await;
    for (status, body) in [
        (403, json!({})),
        (429, json!({})),
        (500, json!({})),
        (503, json!({"id": "nell", "active": false})),
        (200, json!({})),
        (200, json!("active")),
        (200, json!({"id": "nico", "active": false})),
    ] {
        kernoid.says("nell", status, body.clone());
        assert!(leavers.round().await.is_err(), "{status} {body}");
        assert_eq!(keys(&db).await, ["nell", "nico", "dahlia"], "{status} {body}");
    }
    // The others are asked about nevertheless.
    kernoid.knows("dahlia", false);
    assert!(leavers.round().await.is_err());
    assert_eq!(keys(&db).await, ["nell", "nico"]);
    // A kernoid that knows nobody, not even us, is not the right one.
    for id in [OWN, "nell", "nico"] {
        kernoid.forgets(id);
    }
    assert!(leavers.round().await.is_err());
    assert_eq!(keys(&db).await, ["nell", "nico"]);
}

#[sqlx::test(migrations = false)]
async fn without_kernoid_or_a_token_the_keys_stay(db: PgPool) {
    let (kernoid, mut leavers_) = open(&db).await;
    kernoid.knows("nell", false);
    assert!(leavers("http://127.0.0.1:9", "secret", &db).round().await.is_err());
    assert_eq!(keys(&db).await.len(), 3);
    leavers_.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nico", "dahlia"]);

    // A token that ended early: refused once, and then a new one.
    kernoid.knows("nico", false);
    kernoid.forgets_tokens();
    let _ = leavers_.round().await;
    leavers_.round().await.unwrap();
    assert_eq!(keys(&db).await, ["dahlia"]);
}

#[sqlx::test(migrations = false)]
async fn a_key_ends_with_the_role(db: PgPool) {
    let (kernoid, mut leavers) = open(&db).await;
    // Nurse to doctor, and a nurse through a group: both stay. The front desk alone is not enough.
    kernoid.group("nights", &["nico", "someone"]);
    kernoid.roles(&[("doctor", "account", "nell"), ("nurse", "group", "nights"), ("front_desk", "account", "dahlia")]);
    leavers.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nell", "nico"]);
    kernoid.group("nights", &["someone"]);
    leavers.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nell"]);
}

#[sqlx::test(migrations = false)]
async fn every_page_of_role_holders_is_read(db: PgPool) {
    let (kernoid, mut leavers) = open(&db).await;
    kernoid.answers(ROLES, 200, page(&[("nurse", "account", "nell")], Some("two")));
    let second = format!("{ROLES}?cursor=two");
    // Without the second page nobody is judged.
    assert!(leavers.round().await.is_err());
    assert_eq!(keys(&db).await, ["nell", "nico", "dahlia"]);
    kernoid.answers(&second, 200, page(&[("nurse", "account", "nico")], None));
    leavers.round().await.unwrap();
    assert_eq!(keys(&db).await, ["nell", "nico"]);
    // A list without an end.
    kernoid.answers(&second, 200, page(&[("nurse", "account", "nell")], Some("two")));
    assert!(leavers.round().await.is_err());
    assert_eq!(keys(&db).await, ["nell", "nico"]);
}

#[sqlx::test(migrations = false)]
async fn unclear_roles_end_no_key(db: PgPool) {
    let (kernoid, mut leavers) = open(&db).await;
    log_in(&db, "fern", &["doctor"]).await;
    for (status, body) in [
        (403, json!({})),
        (404, json!({})),
        (500, page(&[("nurse", "account", "nell")], None)),
        (200, json!({})),
        (200, page(&[], None)),
        (200, page(&[("front_desk", "account", "nell")], None)),
        (200, page(&[("nurse", "robot", "nell")], None)),
        (200, page(&[("nurse", "account", "nell")], Some("../x"))),
        (200, page(&[("nurse", "group", "gone")], None)),
    ] {
        kernoid.answers(ROLES, status, body.clone());
        assert!(leavers.round().await.is_err(), "{status} {body}");
        assert_eq!(keys(&db).await, ["nell", "nico", "dahlia"], "{status} {body}");
        assert_eq!(logins(&db).await, ["fern"], "{status} {body}");
    }
    // Switched off still counts.
    kernoid.knows("nico", false);
    assert!(leavers.round().await.is_err());
    assert_eq!(keys(&db).await, ["nell", "dahlia"]);
}

async fn log_in(db: &PgPool, who: &str, roles: &[&str]) {
    let principal = serde_json::from_value(json!({"subject": who, "roles": roles})).unwrap();
    let expires_at = Timestamp::now() + SignedDuration::from_hours(1);
    let id = format!("{who} {}", roles.join(" "));
    DbSessions::new(db.clone()).put(&id, Session { principal, id_token: String::new(), expires_at }).await.unwrap();
}

async fn logins(db: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT subject FROM kernoid_auth_sessions ORDER BY subject").fetch_all(db).await.unwrap()
}

#[sqlx::test(migrations = false)]
async fn a_login_ends_when_one_of_its_roles_does(db: PgPool) {
    let (kernoid, mut leavers) = open(&db).await;
    // Without any key, too.
    sqlx::query("UPDATE security_keys SET until = now()").execute(&db).await.unwrap();
    for (who, roles) in [
        ("nell", &["nurse"][..]),
        ("nico", &["nurse", "doctor"]),
        ("dahlia", &["doctor"]),
        ("fern", &["front_desk", "gardener"]),
    ] {
        log_in(&db, who, roles).await;
    }
    kernoid.group("desk", &["fern"]);
    let nico = [("nurse", "account", "nico"), ("doctor", "account", "nico")];
    let others = [("nurse", "account", "nell"), ("doctor", "account", "dahlia"), ("front_desk", "group", "desk")];
    kernoid.roles(&[&nico[..], &others].concat());
    leavers.round().await.unwrap();
    assert_eq!(logins(&db).await, ["dahlia", "fern", "nell", "nico"], "a role that is not ours does not matter");

    // One of two is enough. Another role more is not: it counts from the next login.
    kernoid.roles(&[&nico[..1], &others, &[("doctor", "account", "nell")]].concat());
    leavers.round().await.unwrap();
    assert_eq!(logins(&db).await, ["dahlia", "fern", "nell"]);
    log_in(&db, "nico", &["nurse"]).await;
    leavers.round().await.unwrap();
    assert_eq!(logins(&db).await, ["dahlia", "fern", "nell", "nico"]);

    // Out of the group; and a doctor who is only a nurse now.
    kernoid.group("desk", &[]);
    kernoid.roles(&[("nurse", "account", "nico"), ("nurse", "account", "dahlia"), ("front_desk", "group", "desk")]);
    leavers.round().await.unwrap();
    assert_eq!(logins(&db).await, ["nico"]);
}
