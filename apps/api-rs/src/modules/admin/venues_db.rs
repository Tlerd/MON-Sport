use std::collections::HashMap;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::is_app_unique_violation;
use crate::modules::venues::venue_store::{
    COURT_COLUMNS, CourtRecord, VENUE_COLUMNS, VenueRecord, check_merged, court_views, fetch_venue,
    update_court_row, update_venue_row,
};
use crate::shared::admin_views::{AdminVenueView, OwnerInfo};
use crate::shared::booking::{CourtView, Role};
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::messages::{
    MSG_BAD_OWNER, MSG_COURT_NOT_FOUND, MSG_COURT_TAKEN, MSG_VENUE_NOT_FOUND,
};
use crate::shared::venue_input::{CourtFields, CourtPatch, VenueFields, VenuePatch};

use super::staff_cascade::cascade_lock_staff;

async fn owner_infos(
    conn: &mut PgConnection,
    owner_ids: &[String],
) -> Result<HashMap<String, OwnerInfo>, AppError> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        r#"SELECT id::text, name, phone FROM "User" WHERE id = ANY($1::text[]::uuid[])"#,
    )
    .bind(owner_ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut map = HashMap::new();
    for (id, name, phone) in rows {
        let info = OwnerInfo {
            id: db_uuid(&id)?,
            name,
            phone,
        };
        map.insert(id, info);
    }
    Ok(map)
}

async fn admin_views(
    conn: &mut PgConnection,
    records: &[VenueRecord],
) -> Result<Vec<AdminVenueView>, AppError> {
    let venue_ids: Vec<String> = records.iter().map(|record| record.id.clone()).collect();
    let owner_ids: Vec<String> = records
        .iter()
        .map(|record| record.owner_id.clone())
        .collect();
    let mut courts = court_views(conn, &venue_ids).await?;
    let owners = owner_infos(conn, &owner_ids).await?;
    let mut views = Vec::with_capacity(records.len());
    for record in records {
        let owner = owners
            .get(&record.owner_id)
            .cloned()
            .ok_or(AppError::Db(sqlx::Error::RowNotFound))?;
        let venue = record.view(courts.remove(&record.id).unwrap_or_default())?;
        views.push(AdminVenueView {
            id: venue.id,
            name: venue.name,
            address: venue.address,
            phone: venue.phone,
            opens_at: venue.opens_at,
            closes_at: venue.closes_at,
            courts: venue.courts,
            owner,
        });
    }
    Ok(views)
}

async fn admin_view(conn: &mut PgConnection, id: &str) -> Result<AdminVenueView, AppError> {
    let record = fetch_venue(conn, id)
        .await?
        .ok_or(AppError::Db(sqlx::Error::RowNotFound))?;
    admin_views(conn, std::slice::from_ref(&record))
        .await?
        .into_iter()
        .next()
        .ok_or(AppError::Db(sqlx::Error::RowNotFound))
}

async fn assert_owner(conn: &mut PgConnection, owner_id: &str) -> Result<(), AppError> {
    let row: Option<(Role, bool, bool)> = sqlx::query_as(
        r#"SELECT role, "deletedAt" IS NOT NULL, "lockedAt" IS NOT NULL
           FROM "User" WHERE id = $1::text::uuid FOR SHARE"#,
    )
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some((Role::Owner, false, false)) => Ok(()),
        _ => Err(AppError::bad_request(MSG_BAD_OWNER)),
    }
}

pub async fn list(pool: &PgPool) -> Result<Vec<AdminVenueView>, AppError> {
    let mut conn = pool.acquire().await?;
    let sql = format!(r#"SELECT {VENUE_COLUMNS} FROM "Venue" ORDER BY name ASC"#);
    let records: Vec<VenueRecord> = sqlx::query_as(&sql).fetch_all(&mut *conn).await?;
    admin_views(&mut conn, &records).await
}

pub async fn create(pool: &PgPool, input: &VenueFields) -> Result<AdminVenueView, AppError> {
    let id = Uuid::now_v7().to_string();
    let mut tx = pool.begin().await?;
    assert_owner(&mut tx, &input.owner_id).await?;
    sqlx::query(
        r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3, $4, $5, $6, $7)"#,
    )
    .bind(&id)
    .bind(&input.owner_id)
    .bind(&input.name)
    .bind(&input.address)
    .bind(&input.phone)
    .bind(input.opens_at)
    .bind(input.closes_at)
    .execute(&mut *tx)
    .await?;
    let view = admin_view(&mut tx, &id).await?;
    tx.commit().await?;
    Ok(view)
}

pub async fn update(
    state: &AppState,
    venue_id: Uuid,
    patch: &VenuePatch,
) -> Result<AdminVenueView, AppError> {
    let id = venue_id.to_string();
    let mut tx = state.db.begin().await?;
    sqlx::query(r#"SELECT id FROM "Venue" WHERE id = $1::text::uuid FOR UPDATE"#)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    let stored = fetch_venue(&mut tx, &id)
        .await?
        .ok_or_else(|| AppError::not_found(MSG_VENUE_NOT_FOUND))?;
    check_merged(&stored, patch).map_err(AppError::bad_request)?;
    if let Some(new_owner) = patch.owner_id.as_deref()
        && new_owner != stored.owner_id
    {
        assert_owner(&mut tx, new_owner).await?;
        let now_ms = instant_ms(state.clock.now())?;
        cascade_lock_staff(&mut tx, std::slice::from_ref(&id), now_ms).await?;
    }
    update_venue_row(&mut tx, &id, patch).await?;
    let view = admin_view(&mut tx, &id).await?;
    tx.commit().await?;
    Ok(view)
}

fn court_taken(error: AppError) -> AppError {
    if is_app_unique_violation(&error) {
        AppError::conflict_nestjs(MSG_COURT_TAKEN)
    } else {
        error
    }
}

pub async fn add_court(
    pool: &PgPool,
    venue_id: Uuid,
    input: &CourtFields,
) -> Result<CourtView, AppError> {
    let id = venue_id.to_string();
    let mut conn = pool.acquire().await?;
    if fetch_venue(&mut conn, &id).await?.is_none() {
        return Err(AppError::not_found(MSG_VENUE_NOT_FOUND));
    }
    let sql = format!(
        r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak")
           VALUES ($1::text::uuid, $2::text::uuid, $3, $4::text::"Sport", $5, $6)
           RETURNING {COURT_COLUMNS}"#
    );
    let inserted: Result<CourtRecord, sqlx::Error> = sqlx::query_as(&sql)
        .bind(Uuid::now_v7().to_string())
        .bind(&id)
        .bind(&input.name)
        .bind(input.sport.as_str())
        .bind(input.price_normal)
        .bind(input.price_peak)
        .fetch_one(&mut *conn)
        .await;
    inserted
        .map_err(AppError::from)
        .map_err(court_taken)?
        .view()
}

pub async fn update_court(
    pool: &PgPool,
    court_id: Uuid,
    patch: &CourtPatch,
) -> Result<CourtView, AppError> {
    let id = court_id.to_string();
    let mut conn = pool.acquire().await?;
    let exists: Option<i32> =
        sqlx::query_scalar(r#"SELECT 1 FROM "Court" WHERE id = $1::text::uuid"#)
            .bind(&id)
            .fetch_optional(&mut *conn)
            .await?;
    if exists.is_none() {
        return Err(AppError::not_found(MSG_COURT_NOT_FOUND));
    }
    update_court_row(&mut conn, &id, patch)
        .await
        .map_err(court_taken)?
        .view()
}
