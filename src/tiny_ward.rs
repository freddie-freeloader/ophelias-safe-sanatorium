//! Phase 1: patients, beds, the ward board, emergency access and the log of looks.
//!
//! Every page that shows a patient does so in one transaction: may they see them, what is there, and the line in the log.
//! Names never go into an address, where browsers and servers would keep them: searches are sent as forms.

use axum::{
    Form, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::Deserialize;
use sqlx::PgConnection;

use crate::{
    access::{self, Look, Why, note, sees_everyone, sight},
    pages,
    patients::{self, Details, Problems},
    wards::{self, Placed},
    web::{App, Staff, Stop},
};

type Page = Result<Response, Stop>;

/// More would not be read anyway: searching is quicker.
const LIST: i64 = 50;
const LOOKS: i64 = 200;

pub fn patients() -> Router<App> {
    Router::new()
        .route("/patients", get(list).post(search))
        .route("/patients/new", get(arrival).post(arrive))
        .route("/patients/{id}", get(record))
        .route("/patients/{id}/correct", get(correction).post(correct))
        .route("/patients/{id}/looks", get(looks))
}

pub fn wards() -> Router<App> {
    Router::new()
        .route("/wards", get(board))
        .route("/patients/{id}/bed", post(bed))
        .route("/patients/{id}/discharge", post(discharge))
        .route("/emergency", get(emergency).post(ask_emergency))
}

/// Why `who` may see this patient, or the page that says that they may not.
async fn sighted(db: &mut PgConnection, app: &App, who: &Staff, patient: i64) -> Result<Why, Stop> {
    let why = sight(db, who, app.wards(), patient).await?;
    why.ok_or_else(|| Stop::with(StatusCode::FORBIDDEN, pages::not_yours(app, who)))
}

/// The same, for changing something.
async fn may_change(db: &mut PgConnection, app: &App, who: &Staff, patient: i64) -> Result<Why, Stop> {
    match sighted(db, app, who, patient).await? {
        why if why.may_change() => Ok(why),
        _ => Err(Stop::with(StatusCode::FORBIDDEN, pages::reading_only(app, who, patient))),
    }
}

fn to_record(patient: i64) -> Response {
    Redirect::to(&format!("/patients/{patient}")).into_response()
}

async fn list(who: Staff, State(app): State<App>) -> Page {
    find(&app, &who, "").await
}

#[derive(Deserialize)]
struct Search {
    q: String,
}

async fn search(who: Staff, State(app): State<App>, Form(search): Form<Search>) -> Page {
    find(&app, &who, search.q.trim()).await
}

async fn find(app: &App, who: &Staff, search: &str) -> Page {
    let mut db = app.db.begin().await?;
    let everyone = sees_everyone(who, app.wards());
    let mut found = patients::find(&mut db, &who.subject, everyone.is_some(), search, LIST + 1).await?;
    let more = found.len() as i64 > LIST;
    found.truncate(LIST as usize);
    if !found.is_empty() {
        let ids: Vec<i64> = found.iter().map(|patient| patient.id).collect();
        note(&mut db, who, Look::List, everyone.unwrap_or(Why::OwnWard).key(), &ids, None).await?;
    }
    db.commit().await?;
    Ok(pages::list(app, who, search, &found, more).into_response())
}

/// The beds someone may choose at an arrival: a nurse or doctor those of their wards.
async fn beds_for_arrival(db: &mut PgConnection, app: &App, who: &Staff) -> Result<Vec<wards::Bed>, sqlx::Error> {
    if !app.wards() {
        return Ok(vec![]);
    }
    wards::free_beds(db, &who.subject, sees_everyone(who, true).is_some()).await
}

async fn arrival(who: Staff, State(app): State<App>) -> Page {
    let beds = beds_for_arrival(&mut *app.db.acquire().await?, &app, &who).await?;
    Ok(pages::arrival(&app, &who, &Details::default(), "", &beds, &Problems::new()).into_response())
}

#[derive(Deserialize)]
struct Arrival {
    given_name: String,
    family_name: String,
    born: String,
    contact: String,
    #[serde(default)]
    bed: String,
    /// The answer to "is it one of these?": a patient's id, or `new`.
    #[serde(default)]
    same: String,
}

async fn arrive(who: Staff, State(app): State<App>, Form(form): Form<Arrival>) -> Page {
    let mut db = app.db.begin().await?;
    let beds = beds_for_arrival(&mut db, &app, &who).await?;
    let everyone = sees_everyone(&who, app.wards()).is_some();
    let details =
        Details { given_name: form.given_name, family_name: form.family_name, born: form.born, contact: form.contact };
    let (details, mut problems) = match details.checked(patients::today(&app.zone)) {
        Ok(details) => (details, Problems::new()),
        Err(wrong) => wrong,
    };
    let bed = beds.iter().find(|bed| bed.id.to_string() == form.bed).map(|bed| bed.id);
    if bed.is_none() {
        if !form.bed.is_empty() {
            problems.push(("bed", "This bed is not free any more. Please choose another."));
        } else if !everyone {
            problems.push(("bed", "Please choose a bed, so that your ward sees this person."));
        }
    }
    if !problems.is_empty() {
        let page = pages::arrival(&app, &who, &details, &form.bed, &beds, &problems);
        return Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response());
    }

    // The same person twice would tear their record in two.
    let known = patients::same_person(&mut db, &details).await?;
    let same = known.iter().find(|patient| patient.id.to_string() == form.same);
    if !known.is_empty() && same.is_none() && form.same != "new" {
        let ids: Vec<i64> = known.iter().map(|patient| patient.id).collect();
        note(&mut db, &who, Look::Known, "arrival", &ids, None).await?;
        db.commit().await?;
        return Ok(pages::known(&app, &who, &details, &form.bed, &known).into_response());
    }

    let patient = match same {
        Some(patient) => patient.id,
        None => patients::add(&mut db, &who, &details).await?,
    };
    if let Some(bed) = bed {
        match wards::admit(&mut db, &who, patient, bed).await? {
            Placed::Done => {}
            Placed::Elsewhere => {
                return Err(Stop::with(StatusCode::CONFLICT, pages::in_a_bed_already(&app, &who, patient)));
            }
            Placed::Taken => return Err(Stop::with(StatusCode::CONFLICT, pages::bed_taken(&app, &who, None))),
        }
    }
    db.commit().await?;
    Ok(to_record(patient))
}

async fn record(who: Staff, State(app): State<App>, Path(id): Path<i64>) -> Page {
    let mut db = app.db.begin().await?;
    let why = sighted(&mut db, &app, &who, id).await?;
    let patient = patients::get(&mut db, id).await?;
    let (added, corrections) = patients::history(&mut db, id).await?;
    let way = wards::way(&mut db, id).await?;
    // Moving to another ward has to be possible, and a free bed says nothing about anybody.
    let beds =
        if app.wards() && why.may_change() { wards::free_beds(&mut db, &who.subject, true).await? } else { vec![] };
    note(&mut db, &who, Look::Record, why.key(), &[id], None).await?;
    db.commit().await?;
    Ok(pages::record(&app, &who, &why, &patient, &added, &corrections, &way, &beds).into_response())
}

async fn correction(who: Staff, State(app): State<App>, Path(id): Path<i64>) -> Page {
    let mut db = app.db.begin().await?;
    let why = may_change(&mut db, &app, &who, id).await?;
    let patient = patients::get(&mut db, id).await?;
    note(&mut db, &who, Look::Correction, why.key(), &[id], None).await?;
    db.commit().await?;
    let details = patient.details();
    Ok(pages::correction(&app, &who, id, patient.version, &details, &Problems::new()).into_response())
}

#[derive(Deserialize)]
struct Correct {
    version: i32,
    given_name: String,
    family_name: String,
    born: String,
    contact: String,
}

async fn correct(who: Staff, State(app): State<App>, Path(id): Path<i64>, Form(form): Form<Correct>) -> Page {
    let mut db = app.db.begin().await?;
    may_change(&mut db, &app, &who, id).await?;
    let details =
        Details { given_name: form.given_name, family_name: form.family_name, born: form.born, contact: form.contact };
    let details = match details.checked(patients::today(&app.zone)) {
        Ok(details) => details,
        Err((details, problems)) => {
            let page = pages::correction(&app, &who, id, form.version, &details, &problems);
            return Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response());
        }
    };
    let now = patients::get(&mut db, id).await?;
    let unchanged = now.version == form.version && now.details() == details;
    if !unchanged && !patients::correct(&mut db, &who, id, form.version, &details).await? {
        return Err(Stop::with(StatusCode::CONFLICT, pages::changed_meanwhile(&app, &who, id)));
    }
    db.commit().await?;
    Ok(to_record(id))
}

#[derive(Deserialize)]
struct Lists {
    #[serde(default)]
    lists: Option<String>,
}

async fn looks(who: Staff, State(app): State<App>, Path(id): Path<i64>, Query(query): Query<Lists>) -> Page {
    let lists = query.lists.is_some();
    let mut db = app.db.begin().await?;
    let why = sighted(&mut db, &app, &who, id).await?;
    note(&mut db, &who, Look::Looks, why.key(), &[id], None).await?;
    let looks = access::looks(&mut db, id, lists, LOOKS).await?;
    db.commit().await?;
    Ok(pages::looks(&app, &who, id, &looks, lists, looks.len() as i64 == LOOKS).into_response())
}

#[derive(Deserialize)]
struct Done {
    #[serde(default)]
    done: Option<String>,
}

async fn board(who: Staff, State(app): State<App>, Query(query): Query<Done>) -> Page {
    let everyone = sees_everyone(&who, true);
    let mut db = app.db.begin().await?;
    let lines = wards::board(&mut db, &who.subject, everyone.is_some()).await?;
    let ids: Vec<i64> = lines.iter().filter_map(|line| line.patient).collect();
    if !ids.is_empty() {
        note(&mut db, &who, Look::Board, everyone.unwrap_or(Why::OwnWard).key(), &ids, None).await?;
    }
    db.commit().await?;
    Ok(pages::board(&app, &who, &lines, query.done.as_deref()).into_response())
}

#[derive(Deserialize)]
struct Bed {
    bed: i64,
    /// Where the patient lies as far as the page knew; empty if nowhere.
    #[serde(default)]
    place: String,
}

async fn bed(who: Staff, State(app): State<App>, Path(id): Path<i64>, Form(form): Form<Bed>) -> Page {
    let mut db = app.db.begin().await?;
    may_change(&mut db, &app, &who, id).await?;
    let placed = match form.place.parse() {
        Ok(place) => wards::move_to(&mut db, &who, id, place, form.bed).await?,
        Err(_) => wards::admit(&mut db, &who, id, form.bed).await?,
    };
    match placed {
        Placed::Done => {}
        Placed::Taken => return Err(Stop::with(StatusCode::CONFLICT, pages::bed_taken(&app, &who, Some(id)))),
        Placed::Elsewhere => {
            return Err(Stop::with(StatusCode::CONFLICT, pages::changed_meanwhile(&app, &who, id)));
        }
    }
    let still_mine = sight(&mut db, &who, true, id).await?.is_some();
    db.commit().await?;
    Ok(if still_mine { to_record(id) } else { Redirect::to("/wards?done=moved").into_response() })
}

#[derive(Deserialize)]
struct Discharge {
    place: i64,
}

async fn discharge(who: Staff, State(app): State<App>, Path(id): Path<i64>, Form(form): Form<Discharge>) -> Page {
    let mut db = app.db.begin().await?;
    may_change(&mut db, &app, &who, id).await?;
    if !wards::discharge(&mut db, &who, id, form.place).await? {
        return Err(Stop::with(StatusCode::CONFLICT, pages::changed_meanwhile(&app, &who, id)));
    }
    let still_mine = sight(&mut db, &who, true, id).await?.is_some();
    db.commit().await?;
    Ok(if still_mine { to_record(id) } else { Redirect::to("/wards?done=discharged").into_response() })
}

/// What someone asks for in an emergency: a number, or a name and a birth date; and always a reason.
#[derive(Default, Deserialize)]
pub struct Ask {
    pub number: String,
    pub given_name: String,
    pub family_name: String,
    pub born: String,
    pub reason: String,
}

async fn emergency(who: Staff, State(app): State<App>) -> Page {
    let open = access::open_emergencies(&mut *app.db.acquire().await?, &who).await?;
    Ok(pages::emergency(&app, &who, &open, &Ask::default(), &Problems::new(), None).into_response())
}

async fn ask_emergency(who: Staff, State(app): State<App>, Form(ask): Form<Ask>) -> Page {
    let mut db = app.db.begin().await?;
    let open = access::open_emergencies(&mut db, &who).await?;
    let mut problems = Problems::new();
    let reason = ask.reason.split_whitespace().collect::<Vec<_>>().join(" ");
    match reason.chars().count() {
        0..5 => problems.push(("reason", "Please write in a few words why.")),
        5..=500 => {}
        _ => problems.push(("reason", "Please use at most 500 letters.")),
    }
    let mut wanted = Details::default();
    let number = patients::parse_number(&ask.number);
    if !ask.number.trim().is_empty() {
        if number.is_none() {
            problems.push(("number", "A number looks like P-1001."));
        }
    } else {
        let details = Details {
            given_name: ask.given_name.clone(),
            family_name: ask.family_name.clone(),
            born: ask.born.clone(),
            contact: String::new(),
        };
        match details.checked(patients::today(&app.zone)) {
            Ok(details) => wanted = details,
            Err((_, wrong)) => problems.extend(wrong),
        }
    }
    if !problems.is_empty() {
        let page = pages::emergency(&app, &who, &open, &ask, &problems, None);
        return Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response());
    }

    let found: Vec<i64> = match number {
        Some(id) => sqlx::query_scalar("SELECT id FROM patients WHERE id = $1").bind(id).fetch_all(&mut *db).await?,
        None => patients::same_person(&mut db, &wanted).await?.iter().map(|patient| patient.id).collect(),
    };
    let patient = match found[..] {
        [patient] => patient,
        [] => {
            note(&mut db, &who, Look::EmergencyInVain, "emergency", &[], Some(&reason)).await?;
            db.commit().await?;
            let nobody = "Nobody here fits this. Please check the number, or the name and birth date.";
            let page = pages::emergency(&app, &who, &open, &ask, &problems, Some(nobody));
            return Ok((StatusCode::NOT_FOUND, page).into_response());
        }
        _ => {
            note(&mut db, &who, Look::Known, "emergency", &found, Some(&reason)).await?;
            db.commit().await?;
            let numbers: Vec<String> = found.iter().map(|id| patients::number(*id)).collect();
            let several = format!("More than one person fits: {}. Please use the number.", numbers.join(", "));
            let page = pages::emergency(&app, &who, &open, &ask, &problems, Some(&several));
            return Ok((StatusCode::CONFLICT, page).into_response());
        }
    };
    // Whoever may see the patient anyway needs no emergency.
    if !sight(&mut db, &who, true, patient).await?.is_some_and(|why| why.may_change()) {
        access::give_emergency(&mut db, &who, patient, &reason).await?;
        note(&mut db, &who, Look::Emergency, "emergency", &[patient], Some(&reason)).await?;
    }
    db.commit().await?;
    Ok(to_record(patient))
}
