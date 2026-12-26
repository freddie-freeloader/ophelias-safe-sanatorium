//! Who may see which patient, and the log of who did. All rules are here, asked of the same tables that say who lies where,
//! so that there is no second copy that could disagree.

use sqlx::PgConnection;

use crate::{roles::Role, web::Staff};

/// How long emergency access lasts.
pub const EMERGENCY_MINUTES: i32 = 60;

/// What gives someone the right to see a patient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// The patient lies on a ward the nurse or doctor works on.
    OwnWard,
    /// The front desk receives everyone.
    FrontDesk,
    /// A practice without wards is one small team.
    SmallTeam,
    /// Asked for with a reason, until a time (seconds since 1970).
    Emergency { until: i64 },
}

impl Why {
    pub fn key(&self) -> &'static str {
        match self {
            Why::OwnWard => "own_ward",
            Why::FrontDesk => "front_desk",
            Why::SmallTeam => "small_team",
            Why::Emergency { .. } => "emergency",
        }
    }

    /// Emergency access is for reading.
    pub fn may_change(&self) -> bool {
        !matches!(self, Why::Emergency { .. })
    }
}

/// What gives `who` everyone, if anything does.
pub fn sees_everyone(who: &Staff, wards: bool) -> Option<Why> {
    if !wards {
        return Some(Why::SmallTeam);
    }
    who.roles.contains(&Role::FrontDesk).then_some(Why::FrontDesk)
}

/// Whether `who` may see this patient now, and why. A patient who does not exist looks the same as one who is not theirs.
pub async fn sight(db: &mut PgConnection, who: &Staff, wards: bool, patient: i64) -> Result<Option<Why>, sqlx::Error> {
    if who.clinical() && wards {
        let own: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM patient_now n JOIN ward_staff s ON s.ward = n.ward AND s.until IS NULL
             WHERE n.id = $1 AND s.subject = $2)",
        )
        .bind(patient)
        .bind(&who.subject)
        .fetch_one(&mut *db)
        .await?;
        if own {
            return Ok(Some(Why::OwnWard));
        }
    }
    if let Some(why) = sees_everyone(who, wards) {
        let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT FROM patients WHERE id = $1)")
            .bind(patient)
            .fetch_one(&mut *db)
            .await?;
        return Ok(exists.then_some(why));
    }
    let until: Option<i64> = sqlx::query_scalar(
        "SELECT extract(epoch FROM max(until))::bigint FROM emergencies
         WHERE patient = $1 AND subject = $2 AND until > now()",
    )
    .bind(patient)
    .bind(&who.subject)
    .fetch_one(&mut *db)
    .await?;
    Ok(until.map(|until| Why::Emergency { until }))
}

/// How patients were seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Record,
    Correction,
    Looks,
    Board,
    List,
    /// At an arrival: someone with this name and birth date is known already.
    Known,
    /// Emergency access was given.
    Emergency,
    /// Emergency access was asked for, and nobody was found.
    EmergencyInVain,
    /// Without the server, on a staff computer; joins the log later (`computers`).
    Copy,
}

impl Look {
    pub const ALL: [Look; 9] = [
        Look::Record,
        Look::Correction,
        Look::Looks,
        Look::Board,
        Look::List,
        Look::Known,
        Look::Emergency,
        Look::EmergencyInVain,
        Look::Copy,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Look::Record => "record",
            Look::Correction => "correction",
            Look::Looks => "looks",
            Look::Board => "board",
            Look::List => "list",
            Look::Known => "known",
            Look::Emergency => "emergency",
            Look::EmergencyInVain => "emergency_in_vain",
            Look::Copy => "copy",
        }
    }
}

/// Writes down that `who` sees these patients. Called in the transaction that reads them, before the page goes out: if this
/// cannot be written, nothing is shown.
pub async fn note(
    db: &mut PgConnection,
    who: &Staff,
    what: Look,
    why: &str,
    patients: &[i64],
    detail: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO looks (subject, name, roles, what, why, patients, detail) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&who.subject)
    .bind(&who.name)
    .bind(who.role_names())
    .bind(what.key())
    .bind(why)
    .bind(patients)
    .bind(detail)
    .execute(db)
    .await
    .map(drop)
}

/// A line of the log.
#[derive(sqlx::FromRow)]
pub struct Noted {
    pub at: i64,
    pub name: String,
    pub roles: String,
    pub what: String,
    pub why: String,
    pub detail: Option<String>,
}

/// The newest looks at a patient; `lists` also those where they were one of several.
pub async fn looks(db: &mut PgConnection, patient: i64, lists: bool, limit: i64) -> Result<Vec<Noted>, sqlx::Error> {
    sqlx::query_as(
        "SELECT extract(epoch FROM at)::bigint AS at, name, roles, what, why, detail FROM looks
         WHERE patients @> ARRAY[$1] AND ($2 OR what NOT IN ('board', 'list')) ORDER BY looks.at DESC, id DESC LIMIT $3",
    )
    .bind(patient)
    .bind(lists)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Gives `who` this patient for [`EMERGENCY_MINUTES`].
pub async fn give_emergency(db: &mut PgConnection, who: &Staff, patient: i64, reason: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO emergencies (patient, subject, name, reason, until)
         VALUES ($1, $2, $3, $4, now() + make_interval(mins => $5))",
    )
    .bind(patient)
    .bind(&who.subject)
    .bind(&who.name)
    .bind(reason)
    .bind(EMERGENCY_MINUTES)
    .execute(db)
    .await
    .map(drop)
}

/// The patients `who` has emergency access to now, with its end.
pub async fn open_emergencies(db: &mut PgConnection, who: &Staff) -> Result<Vec<(i64, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT patient, extract(epoch FROM max(until))::bigint FROM emergencies
         WHERE subject = $1 AND until > now() GROUP BY patient ORDER BY 2 DESC",
    )
    .bind(&who.subject)
    .fetch_all(db)
    .await
}
