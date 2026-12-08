use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::shared::booking::{CourtView, Sport, VenueView};

#[derive(sqlx::FromRow)]
struct VenueRow {
    id: Uuid,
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
    id: Uuid,
    #[sqlx(rename = "venueId")]
    venue_id: Uuid,
    name: String,
    sport: Sport,
    #[sqlx(rename = "priceNormal")]
    price_normal: i32,
    #[sqlx(rename = "pricePeak")]
    price_peak: i32,
}

pub async fn list_venues(pool: &PgPool) -> Result<Vec<VenueView>, AppError> {
    let venue_rows: Vec<VenueRow> = sqlx::query_as(
        r#"SELECT id, name, address, phone, "opensAt", "closesAt" FROM "Venue" ORDER BY name ASC"#,
    )
    .fetch_all(pool)
    .await?;

    if venue_rows.is_empty() {
        return Ok(Vec::new());
    }

    let venue_ids: Vec<Uuid> = venue_rows.iter().map(|v| v.id).collect();
    let court_rows: Vec<CourtRow> = sqlx::query_as(
        r#"SELECT id, "venueId", name, sport, "priceNormal", "pricePeak" FROM "Court" WHERE "venueId" = ANY($1) ORDER BY name ASC"#,
    )
    .bind(&venue_ids)
    .fetch_all(pool)
    .await?;

    let mut venues: Vec<VenueView> = Vec::with_capacity(venue_rows.len());
    let mut index_by_id: HashMap<Uuid, usize> = HashMap::with_capacity(venue_rows.len());
    for row in venue_rows {
        let idx = venues.len();
        index_by_id.insert(row.id, idx);
        venues.push(VenueView {
            id: row.id,
            name: row.name,
            address: row.address,
            phone: row.phone,
            opens_at: row.opens_at,
            closes_at: row.closes_at,
            courts: Vec::new(),
        });
    }

    for court in court_rows {
        if let Some(&idx) = index_by_id.get(&court.venue_id) {
            venues[idx].courts.push(CourtView {
                id: court.id,
                name: court.name,
                sport: court.sport,
                price_normal: court.price_normal,
                price_peak: court.price_peak,
            });
        }
    }

    Ok(venues)
}
