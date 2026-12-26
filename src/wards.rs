//! Wards and beds: who lies where. The database itself lets only one patient into a bed.

use sqlx::PgConnection;

use crate::web::Staff;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Bed {
    pub id: i64,
    pub name: String,
    pub ward: String,
}

/// The free beds of all wards, or of those `subject` works on.
pub async fn free_beds(db: &mut PgConnection, subject: &str, everywhere: bool) -> Result<Vec<Bed>, sqlx::Error> {
    sqlx::query_as(
        "SELECT b.id, b.name, w.name AS ward FROM beds b JOIN wards w ON w.id = b.ward
         WHERE NOT EXISTS (SELECT FROM places p WHERE p.bed = b.id AND p.until IS NULL)
         AND ($1 OR w.id IN (SELECT ward FROM ward_staff WHERE subject = $2 AND until IS NULL))
         ORDER BY w.name, b.name",
    )
    .bind(everywhere)
    .bind(subject)
    .fetch_all(db)
    .await
}

/// A line of the ward board: a bed, and who lies in it.
#[derive(sqlx::FromRow)]
pub struct Line {
    pub ward: String,
    pub bed: String,
    pub patient: Option<i64>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub born: Option<String>,
    pub admitted: Option<i64>,
}

const BOARD: &str = "SELECT w.name AS ward, b.name AS bed, n.id AS patient, n.given_name, n.family_name,
        n.born::text AS born, extract(epoch FROM n.admitted)::bigint AS admitted
    FROM beds b JOIN wards w ON w.id = b.ward LEFT JOIN patient_now n ON n.bed = b.id";

pub async fn board(db: &mut PgConnection, subject: &str, everywhere: bool) -> Result<Vec<Line>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{BOARD} WHERE $1 OR w.id IN (SELECT ward FROM ward_staff WHERE subject = $2 AND until IS NULL)
         ORDER BY w.name, b.name"
    )))
    .bind(everywhere)
    .bind(subject)
    .fetch_all(db)
    .await
}

/// The board of one ward.
pub async fn board_of(db: &mut PgConnection, ward: i64) -> Result<Vec<Line>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{BOARD} WHERE w.id = $1 ORDER BY b.name")))
        .bind(ward)
        .fetch_all(db)
        .await
}

/// What came of a wish for a bed.
#[derive(Debug, PartialEq, Eq)]
pub enum Placed {
    Done,
    /// Somebody else lies there, since a moment ago.
    Taken,
    /// The patient is not where the page said.
    Elsewhere,
}

fn placed(result: Result<sqlx::postgres::PgQueryResult, sqlx::Error>) -> Result<Placed, sqlx::Error> {
    match result {
        Ok(_) => Ok(Placed::Done),
        Err(sqlx::Error::Database(error)) if error.constraint() == Some("places_one_patient") => Ok(Placed::Taken),
        Err(sqlx::Error::Database(error)) if error.constraint() == Some("stays_one_open") => Ok(Placed::Elsewhere),
        Err(error) => Err(error),
    }
}

async fn lie_down(db: &mut PgConnection, who: &Staff, stay: i64, bed: i64) -> Result<Placed, sqlx::Error> {
    let sql = "INSERT INTO places (stay, bed, subject, name) VALUES ($1, $2, $3, $4)";
    placed(sqlx::query(sql).bind(stay).bind(bed).bind(&who.subject).bind(&who.name).execute(db).await)
}

/// The beginning of a stay. Anything but [`Placed::Done`] has to be rolled back.
pub async fn admit(db: &mut PgConnection, who: &Staff, patient: i64, bed: i64) -> Result<Placed, sqlx::Error> {
    let stay: Result<i64, sqlx::Error> =
        sqlx::query_scalar("INSERT INTO stays (patient, subject, name) VALUES ($1, $2, $3) RETURNING id")
            .bind(patient)
            .bind(&who.subject)
            .bind(&who.name)
            .fetch_one(&mut *db)
            .await;
    match stay {
        Ok(stay) => lie_down(db, who, stay, bed).await,
        Err(sqlx::Error::Database(error)) if error.constraint() == Some("stays_one_open") => Ok(Placed::Elsewhere),
        Err(error) => Err(error),
    }
}

/// Ends the time in the bed `place`, if it is still this patient's; gives the stay.
async fn get_up(db: &mut PgConnection, patient: i64, place: i64) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE places SET until = now() FROM stays s
         WHERE places.id = $1 AND places.until IS NULL AND s.id = places.stay AND s.patient = $2 RETURNING s.id",
    )
    .bind(place)
    .bind(patient)
    .fetch_optional(db)
    .await
}

/// From the bed `place` to another. Anything but [`Placed::Done`] has to be rolled back.
pub async fn move_to(
    db: &mut PgConnection,
    who: &Staff,
    patient: i64,
    place: i64,
    bed: i64,
) -> Result<Placed, sqlx::Error> {
    match get_up(db, patient, place).await? {
        Some(stay) => lie_down(db, who, stay, bed).await,
        None => Ok(Placed::Elsewhere),
    }
}

/// The end of the stay; `false` if the patient is no longer in the bed `place`.
pub async fn discharge(db: &mut PgConnection, who: &Staff, patient: i64, place: i64) -> Result<bool, sqlx::Error> {
    let Some(stay) = get_up(db, patient, place).await? else { return Ok(false) };
    sqlx::query("UPDATE stays SET until = now(), until_subject = $2, until_name = $3 WHERE id = $1")
        .bind(stay)
        .bind(&who.subject)
        .bind(&who.name)
        .execute(db)
        .await?;
    Ok(true)
}

/// A step of a patient's way through the house.
#[derive(sqlx::FromRow)]
pub struct Step {
    pub at: i64,
    pub name: String,
    /// The bed they came to; none for a discharge.
    pub bed: Option<String>,
    /// Whether this is the first bed of a stay.
    pub first: bool,
}

/// Admissions, moves and discharges, the newest first.
pub async fn way(db: &mut PgConnection, patient: i64) -> Result<Vec<Step>, sqlx::Error> {
    sqlx::query_as(
        "SELECT extract(epoch FROM at)::bigint AS at, name, bed, first FROM (
             SELECT p.since AS at, p.name, w.name || ', ' || b.name AS bed, p.id AS step,
                 NOT EXISTS (SELECT FROM places e WHERE e.stay = p.stay AND e.id < p.id) AS first
             FROM places p JOIN stays s ON s.id = p.stay JOIN beds b ON b.id = p.bed JOIN wards w ON w.id = b.ward
             WHERE s.patient = $1
             UNION ALL
             SELECT s.until, s.until_name, NULL, (SELECT max(id) FROM places WHERE stay = s.id), false
             FROM stays s WHERE s.patient = $1 AND s.until IS NOT NULL
         ) steps ORDER BY step DESC, bed IS NOT NULL",
    )
    .bind(patient)
    .fetch_all(db)
    .await
}
