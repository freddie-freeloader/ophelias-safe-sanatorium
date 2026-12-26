//! Patients: what is known about them, version by version.

use jiff::{civil::Date, tz::TimeZone};
use sqlx::PgConnection;

use crate::web::Staff;

/// What people write down about a patient, as it comes from the form.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    pub given_name: String,
    pub family_name: String,
    /// As `2026-12-26`.
    pub born: String,
    pub contact: String,
}

/// What is wrong with a field of a form, by the field's name.
pub type Problems = Vec<(&'static str, &'static str)>;

impl Details {
    /// Tidied up, or what is wrong.
    pub fn checked(self, today: Date) -> Result<Details, (Details, Problems)> {
        let tidy = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let details = Details {
            given_name: tidy(&self.given_name),
            family_name: tidy(&self.family_name),
            born: self.born.trim().to_owned(),
            contact: tidy(&self.contact),
        };
        let mut problems = Problems::new();
        for (field, text) in [("given_name", &details.given_name), ("family_name", &details.family_name)] {
            if text.is_empty() {
                problems.push((field, "Please write a name."));
            } else if text.chars().count() > 100 {
                problems.push((field, "Please use at most 100 letters."));
            }
        }
        match details.born.parse::<Date>() {
            Ok(born) if born > today => problems.push(("born", "This day has not come yet.")),
            Ok(born) if born.year() < 1890 => problems.push(("born", "This is very long ago. Please check the year.")),
            Ok(_) => {}
            Err(_) => problems.push(("born", "Please choose a day.")),
        }
        if details.contact.chars().count() > 300 {
            problems.push(("contact", "Please use at most 300 letters."));
        }
        if problems.is_empty() { Ok(details) } else { Err((details, problems)) }
    }
}

pub fn today(zone: &TimeZone) -> Date {
    jiff::Timestamp::now().to_zoned_datetime(zone.clone()).date()
}

/// `P-1001` for people, 1001 in the database.
pub fn number(id: i64) -> String {
    format!("P-{id}")
}

pub fn parse_number(text: &str) -> Option<i64> {
    let text = text.trim();
    let digits = text.strip_prefix(['P', 'p']).map(|rest| rest.trim_start_matches(['-', ' '])).unwrap_or(text);
    digits.bytes().all(|byte| byte.is_ascii_digit()).then(|| digits.parse().ok()).flatten()
}

/// A patient as they are now.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Patient {
    pub id: i64,
    pub version: i32,
    pub given_name: String,
    pub family_name: String,
    pub born: String,
    pub contact: String,
    pub admitted: Option<i64>,
    pub place: Option<i64>,
    pub bed_name: Option<String>,
    pub ward_name: Option<String>,
}

impl Patient {
    pub fn details(&self) -> Details {
        Details {
            given_name: self.given_name.clone(),
            family_name: self.family_name.clone(),
            born: self.born.clone(),
            contact: self.contact.clone(),
        }
    }
}

const PATIENT: &str = "SELECT id, version, given_name, family_name, born::text AS born, contact,
    extract(epoch FROM admitted)::bigint AS admitted, place, bed_name, ward_name FROM patient_now n";

pub async fn get(db: &mut PgConnection, id: i64) -> Result<Patient, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{PATIENT} WHERE id = $1"))).bind(id).fetch_one(db).await
}

/// The patients of the wards `subject` works on, or everyone's; those in a bed first. `search`: words of the name, a
/// birth date or a number – every word has to fit.
pub async fn find(
    db: &mut PgConnection,
    subject: &str,
    everyone: bool,
    search: &str,
    limit: i64,
) -> Result<Vec<Patient>, sqlx::Error> {
    let words: Vec<String> = search.split_whitespace().take(8).map(str::to_lowercase).collect();
    // `strpos` takes the words as they are: no wildcards to escape.
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PATIENT} WHERE ($1 OR ward IN (SELECT ward FROM ward_staff WHERE subject = $2 AND until IS NULL))
         AND NOT EXISTS (SELECT FROM unnest($3::text[]) word WHERE strpos(lower(given_name || ' ' || family_name), word) = 0
             AND born::text <> word AND 'p-' || id <> word AND id::text <> word)
         ORDER BY place IS NULL, lower(family_name), lower(given_name), id LIMIT $4"
    )))
    .bind(everyone)
    .bind(subject)
    .bind(words)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Those with this name and birth date, whatever the letters' case.
pub async fn same_person(db: &mut PgConnection, details: &Details) -> Result<Vec<Patient>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PATIENT} WHERE born = $1::text::date AND lower(family_name) = lower($2) AND lower(given_name) = lower($3) ORDER BY id"
    )))
    .bind(&details.born)
    .bind(&details.family_name)
    .bind(&details.given_name)
    .fetch_all(db)
    .await
}

pub async fn add(db: &mut PgConnection, who: &Staff, details: &Details) -> Result<i64, sqlx::Error> {
    let id: i64 = sqlx::query_scalar("INSERT INTO patients DEFAULT VALUES RETURNING id").fetch_one(&mut *db).await?;
    write(db, who, id, 1, details).await?;
    Ok(id)
}

/// Writes the version after `seen`. `false` if someone else has written it meanwhile.
pub async fn correct(
    db: &mut PgConnection,
    who: &Staff,
    id: i64,
    seen: i32,
    details: &Details,
) -> Result<bool, sqlx::Error> {
    let newest: i32 = sqlx::query_scalar("SELECT max(version) FROM patient_versions WHERE patient = $1")
        .bind(id)
        .fetch_one(&mut *db)
        .await?;
    if newest != seen {
        return Ok(false);
    }
    match write(db, who, id, newest + 1, details).await {
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => Ok(false),
        other => other.map(|()| true),
    }
}

async fn write(
    db: &mut PgConnection,
    who: &Staff,
    id: i64,
    version: i32,
    details: &Details,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO patient_versions (patient, version, given_name, family_name, born, contact, subject, name)
         VALUES ($1, $2, $3, $4, $5::text::date, $6, $7, $8)",
    )
    .bind(id)
    .bind(version)
    .bind(&details.given_name)
    .bind(&details.family_name)
    .bind(&details.born)
    .bind(&details.contact)
    .bind(&who.subject)
    .bind(&who.name)
    .execute(db)
    .await
    .map(drop)
}

#[derive(sqlx::FromRow)]
struct Version {
    given_name: String,
    family_name: String,
    born: String,
    contact: String,
    at: i64,
    name: String,
}

/// One correction: who made it, when, and each field with its old and its new value.
pub struct Correction {
    pub at: i64,
    pub name: String,
    pub changes: Vec<(&'static str, String, String)>,
}

/// Who added the patient and when, and every correction since, the newest first.
pub async fn history(db: &mut PgConnection, id: i64) -> Result<((String, i64), Vec<Correction>), sqlx::Error> {
    let versions: Vec<Version> = sqlx::query_as(
        "SELECT given_name, family_name, born::text AS born, contact, extract(epoch FROM at)::bigint AS at, name
         FROM patient_versions WHERE patient = $1 ORDER BY version",
    )
    .bind(id)
    .fetch_all(db)
    .await?;
    let first = versions.first().ok_or(sqlx::Error::RowNotFound)?;
    let added = (first.name.clone(), first.at);
    let mut corrections: Vec<Correction> = versions
        .windows(2)
        .map(|pair| {
            let [old, new] = pair else { unreachable!("windows of two") };
            let changes = [
                ("Given name", &old.given_name, &new.given_name),
                ("Family name", &old.family_name, &new.family_name),
                ("Born", &old.born, &new.born),
                ("Contact", &old.contact, &new.contact),
            ];
            Correction {
                at: new.at,
                name: new.name.clone(),
                changes: changes
                    .into_iter()
                    .filter(|(_, old, new)| old != new)
                    .map(|(field, old, new)| (field, old.clone(), new.clone()))
                    .collect(),
            }
        })
        .collect();
    corrections.reverse();
    Ok((added, corrections))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn details(given: &str, born: &str) -> Details {
        Details { given_name: given.into(), family_name: "Buttercup".into(), born: born.into(), contact: String::new() }
    }

    #[test]
    fn details_are_tidied_and_checked() {
        let today = "2026-12-26".parse().unwrap();
        assert_eq!(details("  Bea   Bo ", "2000-02-29").checked(today).unwrap().given_name, "Bea Bo");
        assert!(details("Bea", "2026-12-26").checked(today).is_ok());
        for wrong in [details(" ", "2000-01-01"), details("Bea", "2026-12-27"), details("Bea", "2001-02-29")] {
            assert_eq!(wrong.checked(today).unwrap_err().1.len(), 1);
        }
    }

    #[test]
    fn numbers_are_read_as_people_write_them() {
        for text in ["P-1001", "p1001", " 1001 ", "P 1001"] {
            assert_eq!(parse_number(text), Some(1001), "{text}");
        }
        for text in ["", "P-", "Bea", "10x", "-5", "99999999999999999999"] {
            assert_eq!(parse_number(text), None, "{text}");
        }
    }
}
