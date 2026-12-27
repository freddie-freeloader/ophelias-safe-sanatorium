//! Switched off in kernoid, and the security key ends: against a kernoid that is made up here, so that it can also be
//! down, wrong or confused. The real one is asked in e2e/outage.spec.js.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use sanatorium::leavers::{Directory, Leavers};
use serde_json::json;
use sqlx::PgPool;

const OWN: &str = "the-sanatorium";

#[derive(Clone, Default)]
struct Kernoid(Arc<Mutex<Inside>>);

#[derive(Default)]
struct Inside {
    /// What is answered about each account; about any other, that there is none.
    accounts: HashMap<String, (u16, String)>,
    tokens: usize,
}

impl Kernoid {
    fn says(&self, id: &str, status: u16, body: serde_json::Value) {
        self.0.lock().unwrap().accounts.insert(id.into(), (status, body.to_string()));
    }

    fn knows(&self, id: &str, active: bool) {
        self.says(id, 200, json!({"id": id, "active": active, "display_name": "Someone"}));
    }

    fn forgets(&self, id: &str) {
        self.0.lock().unwrap().accounts.remove(id);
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

async fn account(State(kernoid): State<Kernoid>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let inside = kernoid.0.lock().unwrap();
    let newest = format!("Bearer token-{}", inside.tokens);
    if headers.get(header::AUTHORIZATION).is_none_or(|it| *it != *newest) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match inside.accounts.get(&id) {
        Some((status, body)) => (StatusCode::from_u16(*status).unwrap(), body.clone()).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// A kernoid, and keys of nell, nico and dahlia, whom it knows.
async fn open(db: &PgPool) -> (Kernoid, Leavers) {
    sanatorium::MIGRATOR.run(db).await.unwrap();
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
        .route("/v1/accounts/{id}", get(account))
        .with_state(kernoid.clone());
    tokio::spawn(async move { axum::serve(listener, routes).await });
    (kernoid, leavers(&issuer, "secret", db))
}

fn leavers(issuer: &str, secret: &str, db: &PgPool) -> Leavers {
    let login =
        json!({"issuer": issuer, "client_id": "x", "redirect_uri": "http://x/auth/callback", "allow_private": true});
    let directory = Directory { client_id: OWN.into(), client_secret: secret.into(), every_seconds: 1 };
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
