use std::collections::HashMap;

use serde_json::{Map, Value, json};
use sqlx::{FromRow, PgConnection};

use crate::error::AppError;
use crate::shared::booking::{CourtView, Sport, VenueView};
use crate::shared::convert::db_uuid;
use crate::shared::venue_input::{CourtPatch, VenuePatch, validate_venue_input};

pub const VENUE_COLUMNS: &str =
    r#"id::text AS id, "ownerId"::text AS "ownerId", name, address, phone, "opensAt", "closesAt""#;
pub const COURT_COLUMNS: &str =
    r#"id::text AS id, "venueId"::text AS "venueId", name, sport, "priceNormal", "pricePeak""#;

#[derive(Debug, FromRow)]
pub struct VenueRecord {
    pub id: String,
    #[sqlx(rename = "ownerId")]
    pub owner_id: String,
    pub name: String,
    pub address: String,
    pub phone: String,
    #[sqlx(rename = "opensAt")]
    pub opens_at: i32,
    #[sqlx(rename = "closesAt")]
    pub closes_at: i32,
}

#[derive(Debug, FromRow)]
pub struct CourtRecord {
    pub id: String,
    #[sqlx(rename = "venueId")]
    pub venue_id: String,
    pub name: String,
    pub sport: Sport,
    #[sqlx(rename = "priceNormal")]
    pub price_normal: i32,
    #[sqlx(rename = "pricePeak")]
    pub price_peak: i32,
}

impl CourtRecord {
    pub fn view(&self) -> Result<CourtView, AppError> {
        Ok(CourtView {
            id: db_uuid(&self.id)?,
            name: self.name.clone(),
            sport: self.sport,
            price_normal: self.price_normal,
            price_peak: self.price_peak,
        })
    }
}

impl VenueRecord {
    pub fn view(&self, courts: Vec<CourtView>) -> Result<VenueView, AppError> {
        Ok(VenueView {
            id: db_uuid(&self.id)?,
            name: self.name.clone(),
            address: self.address.clone(),
            phone: self.phone.clone(),
            opens_at: self.opens_at,
            closes_at: self.closes_at,
            courts,
        })
    }
}

pub async fn court_views(
    conn: &mut PgConnection,
    venue_ids: &[String],
) -> Result<HashMap<String, Vec<CourtView>>, AppError> {
    let mut map: HashMap<String, Vec<CourtView>> = HashMap::new();
    if venue_ids.is_empty() {
        return Ok(map);
    }
    let sql = format!(
        r#"SELECT {COURT_COLUMNS} FROM "Court" WHERE "venueId" = ANY($1::text[]::uuid[]) ORDER BY name ASC"#
    );
    let rows: Vec<CourtRecord> = sqlx::query_as(&sql)
        .bind(venue_ids)
        .fetch_all(&mut *conn)
        .await?;
    for row in &rows {
        map.entry(row.venue_id.clone())
            .or_default()
            .push(row.view()?);
    }
    Ok(map)
}

pub async fn venue_views(
    conn: &mut PgConnection,
    records: &[VenueRecord],
) -> Result<Vec<VenueView>, AppError> {
    let ids: Vec<String> = records.iter().map(|record| record.id.clone()).collect();
    let mut courts = court_views(conn, &ids).await?;
    records
        .iter()
        .map(|record| record.view(courts.remove(&record.id).unwrap_or_default()))
        .collect()
}

pub async fn fetch_venue(
    conn: &mut PgConnection,
    id: &str,
) -> Result<Option<VenueRecord>, AppError> {
    let sql = format!(r#"SELECT {VENUE_COLUMNS} FROM "Venue" WHERE id = $1::text::uuid"#);
    Ok(sqlx::query_as(&sql)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

pub async fn venue_view(conn: &mut PgConnection, id: &str) -> Result<VenueView, AppError> {
    let record = fetch_venue(conn, id)
        .await?
        .ok_or(AppError::Db(sqlx::Error::RowNotFound))?;
    let mut courts = court_views(conn, std::slice::from_ref(&record.id)).await?;
    record.view(courts.remove(&record.id).unwrap_or_default())
}

pub fn check_merged(stored: &VenueRecord, patch: &VenuePatch) -> Result<(), &'static str> {
    let mut map = Map::new();
    map.insert(
        "ownerId".to_owned(),
        json!(patch.owner_id.as_deref().unwrap_or(&stored.owner_id)),
    );
    map.insert(
        "name".to_owned(),
        json!(patch.name.as_deref().unwrap_or(&stored.name)),
    );
    map.insert(
        "address".to_owned(),
        json!(patch.address.as_deref().unwrap_or(&stored.address)),
    );
    map.insert(
        "phone".to_owned(),
        json!(patch.phone.as_deref().unwrap_or(&stored.phone)),
    );
    map.insert(
        "opensAt".to_owned(),
        json!(patch.opens_at.unwrap_or(stored.opens_at)),
    );
    map.insert(
        "closesAt".to_owned(),
        json!(patch.closes_at.unwrap_or(stored.closes_at)),
    );
    validate_venue_input(&Value::Object(map)).map(|_| ())
}

pub async fn update_venue_row(
    conn: &mut PgConnection,
    id: &str,
    patch: &VenuePatch,
) -> Result<(), AppError> {
    sqlx::query(
        r#"UPDATE "Venue" SET
               "ownerId" = COALESCE($2::text::uuid, "ownerId"),
               name = COALESCE($3, name),
               address = COALESCE($4, address),
               phone = COALESCE($5, phone),
               "opensAt" = COALESCE($6, "opensAt"),
               "closesAt" = COALESCE($7, "closesAt")
           WHERE id = $1::text::uuid"#,
    )
    .bind(id)
    .bind(patch.owner_id.as_deref())
    .bind(patch.name.as_deref())
    .bind(patch.address.as_deref())
    .bind(patch.phone.as_deref())
    .bind(patch.opens_at)
    .bind(patch.closes_at)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn update_court_row(
    conn: &mut PgConnection,
    id: &str,
    patch: &CourtPatch,
) -> Result<CourtRecord, AppError> {
    let sql = format!(
        r#"UPDATE "Court" SET
               name = COALESCE($2, name),
               "priceNormal" = COALESCE($3, "priceNormal"),
               "pricePeak" = COALESCE($4, "pricePeak")
           WHERE id = $1::text::uuid
           RETURNING {COURT_COLUMNS}"#
    );
    Ok(sqlx::query_as(&sql)
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.price_normal)
        .bind(patch.price_peak)
        .fetch_one(&mut *conn)
        .await?)
}
