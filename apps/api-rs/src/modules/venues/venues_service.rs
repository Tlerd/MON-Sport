use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::shared::booking::{CourtView, Sport, VenueView};

#[derive(sqlx::FromRow)]
struct VenueRow {
    id: String,
    name: String,
    address: String,
    phone: String,
    #[sqlx(rename = "opensAt")]
    opens_at: i32,
    #[sqlx(rename = "closesAt")]
    closes_at: i32,
}

#[derive(sqlx::FromRow)]
struct CourtRow {
    id: String,
    #[sqlx(rename = "venueId")]
    venue_id: String,
    name: String,
    sport: Sport,
    #[sqlx(rename = "priceNormal")]
    price_normal: i32,
    #[sqlx(rename = "pricePeak")]
    price_peak: i32,
}

fn parse_uuid(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))
}

fn ilike_contains(text: &str) -> String {
    let mut pattern = String::with_capacity(text.len() + 2);
    pattern.push('%');
    for ch in text.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(ch);
    }
    pattern.push('%');
    pattern
}

pub async fn list_venues(pool: &PgPool) -> Result<Vec<VenueView>, AppError> {
    search_venues(pool, None, None).await
}

pub async fn search_venues(
    pool: &PgPool,
    sport: Option<&str>,
    name: Option<&str>,
) -> Result<Vec<VenueView>, AppError> {
    let venue_rows: Vec<VenueRow> = sqlx::query_as(
        r#"SELECT id::text, name, address, phone, "opensAt", "closesAt" FROM "Venue" v
           WHERE ($1::text IS NULL OR EXISTS (SELECT 1 FROM "Court" c WHERE c."venueId" = v.id AND c.sport::text = $1))
             AND ($2::text IS NULL OR v.name ILIKE $2 ESCAPE '\' OR EXISTS (SELECT 1 FROM "Court" c WHERE c."venueId" = v.id AND c.name ILIKE $2 ESCAPE '\'))
           ORDER BY name ASC"#,
    )
    .bind(sport)
    .bind(name.map(ilike_contains))
    .fetch_all(pool)
    .await?;

    if venue_rows.is_empty() {
        return Ok(Vec::new());
    }

    let venue_ids: Vec<String> = venue_rows.iter().map(|v| v.id.clone()).collect();
    let court_rows: Vec<CourtRow> = sqlx::query_as(
        r#"SELECT id::text, "venueId"::text, name, sport, "priceNormal", "pricePeak" FROM "Court" WHERE "venueId" = ANY($1::text[]::uuid[]) ORDER BY name ASC"#,
    )
    .bind(&venue_ids)
    .fetch_all(pool)
    .await?;

    let mut venues: Vec<VenueView> = Vec::with_capacity(venue_rows.len());
    let mut index_by_id: HashMap<Uuid, usize> = HashMap::with_capacity(venue_rows.len());
    for row in venue_rows {
        let id = parse_uuid(&row.id)?;
        let idx = venues.len();
        index_by_id.insert(id, idx);
        venues.push(VenueView {
            id,
            name: row.name,
            address: row.address,
            phone: row.phone,
            opens_at: row.opens_at,
            closes_at: row.closes_at,
            courts: Vec::new(),
        });
    }

    for court in court_rows {
        let venue_id = parse_uuid(&court.venue_id)?;
        if let Some(&idx) = index_by_id.get(&venue_id) {
            venues[idx].courts.push(CourtView {
                id: parse_uuid(&court.id)?,
                name: court.name,
                sport: court.sport,
                price_normal: court.price_normal,
                price_peak: court.price_peak,
            });
        }
    }

    Ok(venues)
}
