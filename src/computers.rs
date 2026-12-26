//! The server's side of the emergency copy: everyone's security key, the staff computers, their copies, and the looks they
//! noted while the server was down.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::{FromRequestParts, Path, Query, State},
    http::{StatusCode, header, request::Parts},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use kernoid_codec::base64::URL_SAFE_NO_PAD;
use kernoid_crypt::secret;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{
    access::{Look, Why, sees_everyone},
    emergency_copy::{self, About, Bed, Copy, Lying, Note, Reader},
    pages, wards,
    web::{App, Staff, Stop},
};

type Page = Result<Response, Stop>;

/// How long someone has to go from the Sanatorium's page to the staff computer's own and touch the key.
const TICKET: Duration = Duration::from_secs(5 * 60);

pub fn routes() -> Router<App> {
    Router::new()
        .route("/key", get(my_key).post(begin))
        .route("/key/remove", post(remove))
        .route("/computers", get(list))
        .route("/computers/{id}/lost", post(lost))
        .route("/computer/copy", get(copy))
        .route("/computer/keys", post(add_key))
        .route("/computer/looks", post(looks))
}

/// Makes a staff computer, or gives one a new token, as the owner of the database.
pub async fn add(owner: &PgPool, name: &str, ward: &str, tablet: bool) -> Result<String, Box<dyn std::error::Error>> {
    let token = secret::token()?;
    let done = sqlx::query(
        "INSERT INTO computers (name, ward, tablet, token_hash) SELECT $1, id, $3, $4 FROM wards WHERE name = $2
         ON CONFLICT (name) WHERE lost_at IS NULL
         DO UPDATE SET ward = excluded.ward, tablet = excluded.tablet, token_hash = excluded.token_hash",
    )
    .bind(name)
    .bind(ward)
    .bind(tablet)
    .bind(secret::lookup_hash(&token))
    .execute(owner)
    .await?;
    if done.rows_affected() == 0 { Err(format!("there is no ward {ward}").into()) } else { Ok(token) }
}

// ---- Everyone's security key ----

/// Who may add a security key on a staff computer now: a staff computer's own page cannot know who is logged in here.
#[derive(Clone, Default)]
pub struct Tickets(Arc<Mutex<HashMap<String, (Instant, Holder)>>>);

struct Holder {
    subject: String,
    name: String,
    roles: String,
}

impl Tickets {
    fn give(&self, who: &Staff) -> Option<String> {
        let ticket = secret::token().ok()?;
        let holder = Holder { subject: who.subject.clone(), name: who.name.clone(), roles: who.role_names() };
        let mut tickets = self.0.lock().ok()?;
        tickets.retain(|_, (since, other)| since.elapsed() < TICKET && other.subject != who.subject);
        tickets.insert(ticket.clone(), (Instant::now(), holder));
        Some(ticket)
    }

    /// Each works once.
    fn take(&self, ticket: &str) -> Option<Holder> {
        let (since, holder) = self.0.lock().ok()?.remove(ticket)?;
        (since.elapsed() < TICKET).then_some(holder)
    }
}

/// Copies are for nurses and doctors.
fn clinical(app: &App, who: &Staff) -> Result<(), Stop> {
    if who.clinical() { Ok(()) } else { Err(Stop::with(StatusCode::FORBIDDEN, pages::no_key_needed(app, who))) }
}

async fn my_key(who: Staff, State(app): State<App>) -> Page {
    clinical(&app, &who)?;
    let key: Option<(i64, String)> = sqlx::query_as(
        "SELECT extract(epoch FROM k.since)::bigint, c.name FROM security_keys k JOIN computers c ON c.id = k.computer
         WHERE k.subject = $1 AND k.until IS NULL",
    )
    .bind(&who.subject)
    .fetch_optional(&app.db)
    .await?;
    Ok(pages::my_key(&app, &who, key.as_ref()).into_response())
}

async fn begin(who: Staff, State(app): State<App>) -> Page {
    clinical(&app, &who)?;
    let ticket = app.tickets.give(&who).ok_or_else(|| Stop::with(StatusCode::SERVICE_UNAVAILABLE, pages::trouble()))?;
    Ok(pages::add_key(&app, &who, &ticket).into_response())
}

async fn remove(who: Staff, State(app): State<App>) -> Page {
    sqlx::query("UPDATE security_keys SET until = now() WHERE subject = $1 AND until IS NULL")
        .bind(&who.subject)
        .execute(&app.db)
        .await?;
    Ok(Redirect::to("/key").into_response())
}

// ---- Staff computers, as people see them ----

#[derive(sqlx::FromRow)]
pub struct Listed {
    pub id: i64,
    pub name: String,
    pub ward: String,
    pub tablet: bool,
    pub seen_at: Option<i64>,
    pub lost_at: Option<i64>,
    pub lost_name: Option<String>,
}

/// Those of the wards `who` works on, or all.
async fn listed(app: &App, who: &Staff) -> Result<Vec<Listed>, sqlx::Error> {
    sqlx::query_as(
        "SELECT c.id, c.name, w.name AS ward, c.tablet, extract(epoch FROM c.seen_at)::bigint AS seen_at,
             extract(epoch FROM c.lost_at)::bigint AS lost_at, c.lost_name
         FROM computers c JOIN wards w ON w.id = c.ward
         WHERE $1 OR c.ward IN (SELECT ward FROM ward_staff WHERE subject = $2 AND until IS NULL)
         ORDER BY c.lost_at IS NOT NULL, w.name, c.name, c.id",
    )
    .bind(sees_everyone(who, true).is_some())
    .bind(&who.subject)
    .fetch_all(&app.db)
    .await
}

#[derive(Deserialize)]
struct Done {
    #[serde(default)]
    done: Option<String>,
}

async fn list(who: Staff, State(app): State<App>, Query(query): Query<Done>) -> Page {
    Ok(pages::computers(&app, &who, &listed(&app, &who).await?, query.done.is_some()).into_response())
}

async fn lost(who: Staff, State(app): State<App>, Path(id): Path<i64>) -> Page {
    if !listed(&app, &who).await?.iter().any(|computer| computer.id == id) {
        return Err(Stop::Page(crate::web::missing()));
    }
    sqlx::query(
        "UPDATE computers SET lost_at = now(), lost_subject = $2, lost_name = $3 WHERE id = $1 AND lost_at IS NULL",
    )
    .bind(id)
    .bind(&who.subject)
    .bind(&who.name)
    .execute(&app.db)
    .await?;
    Ok(Redirect::to("/computers?done=lost").into_response())
}

// ---- Staff computers, as they ask by themselves ----

/// A staff computer that showed its token.
#[derive(sqlx::FromRow)]
struct Computer {
    id: i64,
    name: String,
    ward: i64,
    ward_name: String,
    tablet: bool,
    lost: bool,
}

impl FromRequestParts<App> for Computer {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Computer, Response> {
        let token =
            parts.headers.get(header::AUTHORIZATION).and_then(|value| value.to_str().ok()?.strip_prefix("Bearer "));
        let Some(token) = token else { return Err(StatusCode::UNAUTHORIZED.into_response()) };
        let computer: Option<Computer> = sqlx::query_as(
            "SELECT c.id, c.name, c.ward, w.name AS ward_name, c.tablet, c.lost_at IS NOT NULL AS lost
             FROM computers c JOIN wards w ON w.id = c.ward WHERE c.token_hash = $1",
        )
        .bind(secret::lookup_hash(token))
        .fetch_optional(&app.db)
        .await
        .map_err(|error| failed(error).into_response())?;
        computer.ok_or_else(|| StatusCode::UNAUTHORIZED.into_response())
    }
}

/// For programs: no page, only what went wrong.
fn failed(error: sqlx::Error) -> StatusCode {
    tracing::error!(%error, "the database failed");
    StatusCode::SERVICE_UNAVAILABLE
}

/// The ward's board, sealed to the nurses and doctors who work there now and have a security key. `410` once the
/// computer is lost: it deletes what it has.
async fn copy(computer: Computer, State(app): State<App>) -> Result<Json<Copy>, StatusCode> {
    if computer.lost {
        return Err(StatusCode::GONE);
    }
    let (about, readers, beds) = gather(&computer, &app).await.map_err(failed)?;
    // Some arithmetic for each reader.
    let copy = tokio::task::spawn_blocking(move || emergency_copy::make(about, &readers, &beds)).await;
    match copy {
        Ok(Ok(copy)) => Ok(Json(copy)),
        _ => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn gather(computer: &Computer, app: &App) -> Result<(About, Vec<Reader>, Vec<Bed>), sqlx::Error> {
    let mut db = app.db.begin().await?;
    // One picture of the ward, even if someone is moved meanwhile.
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ").execute(&mut *db).await?;
    let beds: Vec<Bed> = wards::board_of(&mut db, computer.ward)
        .await?
        .into_iter()
        .map(|line| Bed {
            name: line.bed,
            patient: line.patient.map(|id| Lying {
                id,
                name: [line.given_name, line.family_name].into_iter().flatten().collect::<Vec<_>>().join(" "),
                born: line.born.unwrap_or_default(),
                admitted: line.admitted.unwrap_or_default(),
            }),
        })
        .collect();
    let readers: Vec<Reader> = sqlx::query_as(
        "SELECT k.subject, k.name, k.credential, k.receiving FROM security_keys k
         JOIN ward_staff s ON s.subject = k.subject AND s.until IS NULL
         WHERE s.ward = $1 AND k.until IS NULL ORDER BY k.subject",
    )
    .bind(computer.ward)
    .fetch_all(&mut *db)
    .await?;

    let mut patients: Vec<i64> = beds.iter().filter_map(|bed| Some(bed.patient.as_ref()?.id)).collect();
    patients.sort_unstable();
    let subjects: Vec<&str> = readers.iter().map(|reader| reader.subject.as_str()).collect();
    let made_at: i64 = sqlx::query_scalar("SELECT extract(epoch FROM now())::bigint").fetch_one(&mut *db).await?;
    let ends_at = made_at + emergency_copy::lifetime(computer.tablet);
    let same: Option<i64> = sqlx::query_scalar(
        "UPDATE copies SET until = to_timestamp($4) WHERE patients = $2 AND subjects = $3
         AND id = (SELECT id FROM copies WHERE computer = $1 ORDER BY id DESC LIMIT 1) RETURNING id",
    )
    .bind(computer.id)
    .bind(&patients)
    .bind(&subjects)
    .bind(ends_at as f64)
    .fetch_optional(&mut *db)
    .await?;
    let copy = match same {
        Some(copy) => copy,
        None => {
            sqlx::query_scalar(
                "INSERT INTO copies (computer, patients, subjects, until) VALUES ($1, $2, $3, to_timestamp($4)) RETURNING id",
            )
            .bind(computer.id)
            .bind(&patients)
            .bind(&subjects)
            .bind(ends_at as f64)
            .fetch_one(&mut *db)
            .await?
        }
    };
    sqlx::query("UPDATE computers SET seen_at = now() WHERE id = $1 AND lost_at IS NULL")
        .bind(computer.id)
        .execute(&mut *db)
        .await?;
    db.commit().await?;
    let about = About { copy, computer: computer.name.clone(), ward: computer.ward_name.clone(), made_at, ends_at };
    Ok((about, readers, beds))
}

/// What a staff computer sends when someone touched their key there. The key's secret stays there.
#[derive(Serialize, Deserialize)]
pub struct NewKey {
    pub ticket: String,
    pub credential: String,
    /// The public half.
    pub receiving: String,
}

async fn add_key(
    computer: Computer,
    State(app): State<App>,
    Json(new): Json<NewKey>,
) -> Result<StatusCode, StatusCode> {
    if computer.lost {
        return Err(StatusCode::GONE);
    }
    let receiving = URL_SAFE_NO_PAD.decode(&new.receiving).map_err(|_| StatusCode::BAD_REQUEST)?;
    let fits = (1..=2000).contains(&new.credential.len()) && URL_SAFE_NO_PAD.decode(&new.credential).is_ok();
    if !fits || !emergency_copy::is_receiving(&receiving) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let holder = app.tickets.take(&new.ticket).ok_or(StatusCode::FORBIDDEN)?;
    let write = async {
        let mut db = app.db.begin().await?;
        sqlx::query("UPDATE security_keys SET until = now() WHERE subject = $1 AND until IS NULL")
            .bind(&holder.subject)
            .execute(&mut *db)
            .await?;
        sqlx::query(
            "INSERT INTO security_keys (subject, name, roles, credential, receiving, computer)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(&holder.subject)
        .bind(&holder.name)
        .bind(&holder.roles)
        .bind(&new.credential)
        .bind(&receiving)
        .bind(computer.id)
        .execute(&mut *db)
        .await?;
        db.commit().await
    };
    write.await.map_err(failed)?;
    Ok(StatusCode::NO_CONTENT)
}

/// The looks a staff computer noted, into the log; even from one that is lost meanwhile. Answers with the ids of those that
/// are in the log now. A note about a copy the computer never had is left out.
async fn looks(
    computer: Computer,
    State(app): State<App>,
    Json(notes): Json<Vec<Note>>,
) -> Result<Json<Vec<String>>, StatusCode> {
    let mut noted = vec![];
    for note in notes {
        // Its clock may be wrong, but nothing was seen in the future.
        let known = sqlx::query(
            "INSERT INTO looks (at, subject, name, roles, what, why, patients, detail, note)
             SELECT least(to_timestamp($4), now()), k.subject, k.name, k.roles, $6, $7, c.patients, $8, $1
             FROM copies c JOIN LATERAL (
                 SELECT * FROM security_keys k WHERE k.subject = $3 AND k.subject = ANY (c.subjects) ORDER BY id DESC LIMIT 1
             ) k ON true
             WHERE c.id = $2 AND c.computer = $5
             ON CONFLICT (note) DO NOTHING",
        )
        .bind(&note.id)
        .bind(note.copy)
        .bind(&note.subject)
        .bind(note.at as f64)
        .bind(computer.id)
        .bind(Look::Copy.key())
        .bind(Why::OwnWard.key())
        .bind(&computer.name)
        .execute(&app.db)
        .await
        .map_err(failed)?
        .rows_affected()
            == 1;
        let known = known
            || sqlx::query_scalar("SELECT EXISTS (SELECT FROM looks WHERE note = $1)")
                .bind(&note.id)
                .fetch_one(&app.db)
                .await
                .map_err(failed)?;
        if known {
            noted.push(note.id);
        } else {
            tracing::warn!(computer = computer.name, copy = note.copy, "a note about a copy that was never given");
        }
    }
    Ok(Json(noted))
}
