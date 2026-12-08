use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::auth::AuthUser;
use crate::shared::booking::{CourtView, Role, VenueView};
use crate::shared::convert::db_uuid;
use crate::shared::messages::{MSG_COURT_NOT_FOUND, MSG_FORBIDDEN, MSG_VENUE_NOT_FOUND};
use crate::shared::venue_input::{CourtPatch, VenuePatch};

use super::venue_store::{
    VENUE_COLUMNS, VenueRecord, check_merged, fetch_venue, update_court_row, update_venue_row,
    venue_view, venue_views,
};

#[derive(Debug, Clone, Copy)]
pub enum VenueScope {
    Owner(Uuid),
    Venue(Uuid),
}

pub fn scope_of(user: &AuthUser) -> Result<VenueScope, AppError> {
    match user.role {
        Role::Owner => Ok(VenueScope::Owner(user.id)),
        Role::Staff => user
            .staff_venue_id
            .map(VenueScope::Venue)
            .ok_or_else(|| AppError::forbidden(MSG_FORBIDDEN)),
        Role::Admin | Role::User => Err(AppError::forbidden(MSG_FORBIDDEN)),
    }
}

pub async fn list_mine(pool: &PgPool, scope: VenueScope) -> Result<Vec<VenueView>, AppError> {
    let mut conn = pool.acquire().await?;
    let (filter, id) = match scope {
        VenueScope::Owner(id) => (r#""ownerId""#, id),
        VenueScope::Venue(id) => ("id", id),
    };
    let sql = format!(
        r#"SELECT {VENUE_COLUMNS} FROM "Venue" WHERE {filter} = $1::text::uuid ORDER BY name ASC"#
    );
    let records: Vec<VenueRecord> = sqlx::query_as(&sql)
        .bind(id.to_string())
        .fetch_all(&mut *conn)
        .await?;
    venue_views(&mut conn, &records).await
}

pub async fn update_venue(
    pool: &PgPool,
    owner_id: Uuid,
    venue_id: Uuid,
    patch: &VenuePatch,
) -> Result<VenueView, AppError> {
    let id = venue_id.to_string();
    let mut tx = pool.begin().await?;
    sqlx::query(r#"SELECT id FROM "Venue" WHERE id = $1::text::uuid FOR UPDATE"#)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    let stored = fetch_venue(&mut tx, &id)
        .await?
        .ok_or_else(|| AppError::not_found(MSG_VENUE_NOT_FOUND))?;
    if db_uuid(&stored.owner_id)? != owner_id {
        return Err(AppError::not_found(MSG_VENUE_NOT_FOUND));
    }
    check_merged(&stored, patch).map_err(AppError::bad_request)?;
    update_venue_row(&mut tx, &id, patch).await?;
    let view = venue_view(&mut tx, &id).await?;
    tx.commit().await?;
    Ok(view)
}

pub async fn update_court(
    pool: &PgPool,
    owner_id: Uuid,
    court_id: Uuid,
    patch: &CourtPatch,
) -> Result<CourtView, AppError> {
    let id = court_id.to_string();
    let mut tx = pool.begin().await?;
    let venue_id: Option<String> =
        sqlx::query_scalar(r#"SELECT "venueId"::text FROM "Court" WHERE id = $1::text::uuid"#)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;
    let venue_id = venue_id.ok_or_else(|| AppError::not_found(MSG_COURT_NOT_FOUND))?;
    sqlx::query(r#"SELECT id FROM "Venue" WHERE id = $1::text::uuid FOR SHARE"#)
        .bind(&venue_id)
        .execute(&mut *tx)
        .await?;
    let venue_owner: Option<String> =
        sqlx::query_scalar(r#"SELECT "ownerId"::text FROM "Venue" WHERE id = $1::text::uuid"#)
            .bind(&venue_id)
            .fetch_optional(&mut *tx)
            .await?;
    let is_owner = match venue_owner {
        Some(owner) => db_uuid(&owner)? == owner_id,
        None => false,
    };
    if !is_owner {
        return Err(AppError::not_found(MSG_COURT_NOT_FOUND));
    }
    let record = update_court_row(&mut tx, &id, patch).await?;
    let view = record.view()?;
    tx.commit().await?;
    Ok(view)
}
