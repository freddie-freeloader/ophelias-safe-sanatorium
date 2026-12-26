//! The house itself – its wards, their beds and who works there –, from a file, written into the database by its owner
//! (`sanatorium house`). The same file again changes nothing; wards and beds are only added, because people lay in them.

use serde::Deserialize;
use sqlx::PgPool;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct House {
    ward: Vec<Ward>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ward {
    name: String,
    beds: Vec<String>,
    /// Account ids of kernoid. Whoever is no longer named here stops seeing the ward's patients at once.
    staff: Vec<String>,
}

impl House {
    pub async fn write(&self, db: &PgPool) -> Result<(), sqlx::Error> {
        let mut db = db.begin().await?;
        for ward in &self.ward {
            sqlx::query("INSERT INTO wards (name) VALUES ($1) ON CONFLICT DO NOTHING")
                .bind(&ward.name)
                .execute(&mut *db)
                .await?;
            let id: i64 =
                sqlx::query_scalar("SELECT id FROM wards WHERE name = $1").bind(&ward.name).fetch_one(&mut *db).await?;
            sqlx::query("INSERT INTO beds (ward, name) SELECT $1, unnest($2::text[]) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(&ward.beds)
                .execute(&mut *db)
                .await?;
            sqlx::query(
                "UPDATE ward_staff SET until = now() WHERE ward = $1 AND until IS NULL AND subject <> ALL ($2::text[])",
            )
            .bind(id)
            .bind(&ward.staff)
            .execute(&mut *db)
            .await?;
            sqlx::query(
                "INSERT INTO ward_staff (ward, subject) SELECT $1, unnest($2::text[])
                 ON CONFLICT (subject, ward) WHERE until IS NULL DO NOTHING",
            )
            .bind(id)
            .bind(&ward.staff)
            .execute(&mut *db)
            .await?;
        }
        db.commit().await
    }
}
