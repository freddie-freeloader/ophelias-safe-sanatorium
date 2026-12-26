//! The web server: who may come in, and what is where.

use std::{collections::BTreeSet, error::Error, sync::Arc};

use axum::{
    Router,
    extract::{FromRef, FromRequestParts, Path, Query, Request, State},
    http::{HeaderValue, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use kernoid_auth::{
    relying::{RelyingParty, Settings},
    sessions::Sessions,
    web::Auth,
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::{
    pages,
    parts::{Edition, Part},
    roles::Role,
};

/// Everything a page needs comes from the Sanatorium itself, so that it works without the internet.
const POLICY: &str = "default-src 'none'; style-src 'self'; font-src 'self'; script-src 'self'; connect-src 'self'; \
                      img-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

#[derive(Clone)]
pub struct App {
    auth: Auth,
    edition: Edition,
    parts: Arc<BTreeSet<Part>>,
    db: Option<PgPool>,
}

impl FromRef<App> for Auth {
    fn from_ref(app: &App) -> Auth {
        app.auth.clone()
    }
}

/// `db` is asked by `/readyz`; without one, only the program itself answers.
pub fn app(
    login: Settings,
    sessions: Arc<dyn Sessions>,
    edition: Edition,
    parts: BTreeSet<Part>,
    db: Option<PgPool>,
) -> Result<Router, Box<dyn Error>> {
    let origin =
        login.redirect_uri.strip_suffix("/auth/callback").ok_or("login.redirect_uri must end in /auth/callback")?;
    let goodbye = format!("{origin}/goodbye");
    let auth = Auth::new(RelyingParty::new(login)?, sessions).with_after_logout(goodbye).with_after_failure("/welcome");
    Ok(Router::new()
        .route("/", get(home))
        .route("/{part}", get(part))
        .route("/welcome", get(welcome))
        .route("/goodbye", get(async || pages::goodbye()))
        .route("/readyz", get(readyz))
        .route("/static/{file}", get(file))
        .merge(Auth::routes())
        .fallback(async || missing())
        .layer(middleware::from_fn(protect))
        .with_state(App { auth, edition, parts: Arc::new(parts), db }))
}

/// Someone who works here: logged in, with at least one of the Sanatorium's roles.
pub struct Staff {
    pub name: String,
    pub roles: BTreeSet<Role>,
}

impl FromRequestParts<App> for Staff {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Staff, Response> {
        let who = app.auth.principal(&parts.method, &parts.headers).await.map_err(|answer| match answer.status() {
            StatusCode::UNAUTHORIZED => Redirect::to("/welcome").into_response(),
            status => (status, pages::trouble()).into_response(),
        })?;
        let roles = Role::known(&who.roles);
        if roles.is_empty() {
            return Err((StatusCode::FORBIDDEN, pages::no_role()).into_response());
        }
        Ok(Staff { name: who.name.unwrap_or_else(|| "you".into()), roles })
    }
}

async fn home(staff: Staff, State(app): State<App>) -> Response {
    pages::home(&staff, app.edition, &app.parts).into_response()
}

async fn part(staff: Staff, State(app): State<App>, Path(path): Path<String>) -> Response {
    match Part::at(&path).filter(|part| app.parts.contains(part)) {
        Some(part) => pages::empty_part(&staff, part).into_response(),
        None => missing(),
    }
}

#[derive(Deserialize)]
struct Failed {
    error: Option<String>,
}

async fn welcome(Query(failed): Query<Failed>) -> Response {
    pages::welcome(failed.error.as_deref()).into_response()
}

async fn readyz(State(app): State<App>) -> StatusCode {
    match &app.db {
        Some(db) if sqlx::query("SELECT 1").execute(db).await.is_err() => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::OK,
    }
}

fn missing() -> Response {
    (StatusCode::NOT_FOUND, pages::missing()).into_response()
}

async fn file(Path(name): Path<String>) -> Response {
    const WOFF2: &str = "font/woff2";
    let (kind, bytes): (&str, &'static [u8]) = match name.as_str() {
        "style.css" => ("text/css; charset=utf-8", include_bytes!("../static/style.css")),
        "app.js" => ("text/javascript; charset=utf-8", include_bytes!("../static/app.js")),
        "fraunces-500-latin.woff2" => (WOFF2, include_bytes!("../static/fonts/fraunces-500-latin.woff2")),
        "fraunces-500-latin-ext.woff2" => (WOFF2, include_bytes!("../static/fonts/fraunces-500-latin-ext.woff2")),
        "outfit-400-latin.woff2" => (WOFF2, include_bytes!("../static/fonts/outfit-400-latin.woff2")),
        "outfit-400-latin-ext.woff2" => (WOFF2, include_bytes!("../static/fonts/outfit-400-latin-ext.woff2")),
        "outfit-600-latin.woff2" => (WOFF2, include_bytes!("../static/fonts/outfit-600-latin.woff2")),
        "outfit-600-latin-ext.woff2" => (WOFF2, include_bytes!("../static/fonts/outfit-600-latin-ext.woff2")),
        _ => return missing(),
    };
    ([(header::CONTENT_TYPE, kind), (header::CACHE_CONTROL, "no-cache")], bytes).into_response()
}

/// On every answer: nothing from elsewhere, and pages about people are not kept by the browser.
async fn protect(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    headers.entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    response
}
