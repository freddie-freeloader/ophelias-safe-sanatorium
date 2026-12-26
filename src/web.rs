//! The web server: who may come in, and what is where.

use std::{collections::BTreeSet, error::Error, sync::Arc};

use axum::{
    Router,
    extract::{FromRef, FromRequestParts, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use jiff::tz::TimeZone;
use kernoid_auth::{
    relying::{RelyingParty, Settings},
    sessions::Sessions,
    web::Auth,
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::{
    computers, pages,
    parts::{Edition, Part},
    roles::Role,
    tiny_ward,
};

/// Everything a page needs comes from the Sanatorium itself, so that it works without the internet.
const POLICY: &str = "default-src 'none'; style-src 'self'; font-src 'self'; script-src 'self'; connect-src 'self'; \
                      img-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

#[derive(Clone)]
pub struct App {
    auth: Auth,
    /// Where the program is reached, `https://sanatorium.example`.
    origin: Arc<str>,
    pub edition: Edition,
    pub parts: Arc<BTreeSet<Part>>,
    pub zone: TimeZone,
    pub staff_computer_port: u16,
    pub tickets: computers::Tickets,
    pub db: PgPool,
}

impl App {
    /// Whether there are wards; without them everyone is one small team.
    pub fn wards(&self) -> bool {
        self.parts.contains(&Part::Wards)
    }
}

impl FromRef<App> for Auth {
    fn from_ref(app: &App) -> Auth {
        app.auth.clone()
    }
}

pub fn app(
    login: Settings,
    sessions: Arc<dyn Sessions>,
    edition: Edition,
    parts: BTreeSet<Part>,
    zone: TimeZone,
    staff_computer_port: u16,
    db: PgPool,
) -> Result<Router, Box<dyn Error>> {
    let origin =
        login.redirect_uri.strip_suffix("/auth/callback").ok_or("login.redirect_uri must end in /auth/callback")?;
    let origin: Arc<str> = origin.into();
    let auth = Auth::new(RelyingParty::new(login)?, sessions)
        .with_after_logout(format!("{origin}/goodbye"))
        .with_after_failure("/welcome");
    let mut routes = Router::new()
        .route("/", get(home))
        .route("/{part}", get(part))
        .route("/welcome", get(welcome))
        .route("/goodbye", get(async || pages::goodbye()))
        .route("/readyz", get(readyz))
        .route("/static/{file}", get(file))
        .merge(tiny_ward::patients());
    if parts.contains(&Part::Wards) {
        routes = routes.merge(tiny_ward::wards()).merge(computers::routes());
    }
    Ok(routes.merge(Auth::routes()).fallback(async || missing()).layer(middleware::from_fn(protect)).with_state(App {
        auth,
        origin,
        edition,
        parts: Arc::new(parts),
        zone,
        staff_computer_port,
        tickets: Default::default(),
        db,
    }))
}

/// Someone who works here: logged in, with at least one of the Sanatorium's roles.
///
/// Our forms are plain HTML and work without scripts, so they cannot send kernoid-auth's header against requests from
/// other sites. The browser's `Origin` is checked instead: what changes something has to come from our own pages.
pub struct Staff {
    /// kernoid's id of the account.
    pub subject: String,
    pub name: String,
    pub roles: BTreeSet<Role>,
}

impl Staff {
    pub fn role_names(&self) -> String {
        self.roles.iter().map(|role| role.name()).collect::<Vec<_>>().join(", ")
    }

    /// Nurses and doctors.
    pub fn clinical(&self) -> bool {
        self.roles.contains(&Role::Nurse) || self.roles.contains(&Role::Doctor)
    }
}

impl FromRequestParts<App> for Staff {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Staff, Response> {
        if !matches!(parts.method, Method::GET | Method::HEAD) && !from_our_pages(&parts.headers, &app.origin) {
            return Err((StatusCode::FORBIDDEN, pages::from_elsewhere()).into_response());
        }
        let who = app.auth.principal(&Method::GET, &parts.headers).await.map_err(|answer| match answer.status() {
            StatusCode::UNAUTHORIZED => Redirect::to("/welcome").into_response(),
            status => (status, pages::login_trouble()).into_response(),
        })?;
        let roles = Role::known(&who.roles);
        if roles.is_empty() {
            return Err((StatusCode::FORBIDDEN, pages::no_role()).into_response());
        }
        let name = who.name.filter(|name| !name.trim().is_empty()).unwrap_or_else(|| who.subject.clone());
        Ok(Staff { subject: who.subject, name, roles })
    }
}

fn from_our_pages(headers: &HeaderMap, origin: &str) -> bool {
    headers.get(header::ORIGIN).is_some_and(|value| value.as_bytes() == origin.as_bytes())
}

/// A request that ends early: with a page of its own, or because the database failed.
pub enum Stop {
    Page(Response),
    Database(sqlx::Error),
}

impl Stop {
    pub fn with(status: StatusCode, page: impl IntoResponse) -> Stop {
        Stop::Page((status, page).into_response())
    }
}

impl From<sqlx::Error> for Stop {
    fn from(error: sqlx::Error) -> Stop {
        Stop::Database(error)
    }
}

impl IntoResponse for Stop {
    fn into_response(self) -> Response {
        match self {
            Stop::Page(response) => response,
            Stop::Database(error) => {
                tracing::error!(%error, "the database failed");
                (StatusCode::SERVICE_UNAVAILABLE, pages::trouble()).into_response()
            }
        }
    }
}

async fn home(who: Staff, State(app): State<App>) -> Response {
    pages::home(&app, &who).into_response()
}

/// The parts that are not built yet.
async fn part(who: Staff, State(app): State<App>, Path(path): Path<String>) -> Response {
    match Part::at(&path).filter(|part| app.parts.contains(part) && !part.built()) {
        Some(part) => pages::empty_part(&app, &who, part).into_response(),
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
    match sqlx::query("SELECT 1").execute(&app.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

pub fn missing() -> Response {
    (StatusCode::NOT_FOUND, pages::missing()).into_response()
}

pub async fn file(Path(name): Path<String>) -> Response {
    const WOFF2: &str = "font/woff2";
    let (kind, bytes): (&str, &'static [u8]) = match name.as_str() {
        "style.css" => ("text/css; charset=utf-8", include_bytes!("../static/style.css")),
        "app.js" => ("text/javascript; charset=utf-8", include_bytes!("../static/app.js")),
        "staff-computer.js" => ("text/javascript; charset=utf-8", include_bytes!("../static/staff-computer.js")),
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
pub async fn protect(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    // Not `no-referrer`: browsers would then send `Origin: null` with our own forms.
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    response
}
