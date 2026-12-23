use sqlx::{FromRow, PgConnection};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::{Clock, is_exclusion_violation};
use crate::modules::notifications::service::create_notification;
use crate::modules::venues::owner_service::VenueScope;
use crate::shared::booking::{BookingSource, BookingStatus};
use crate::shared::booking_time::{
    MINUTE_MS, is_long_enough, is_on_grid, minute_of_day_vn, to_unix_ms,
};
use crate::shared::messages::{
    MSG_CLOSED, MSG_COURT_NOT_FOUND, MSG_SLOT_GRID, MSG_SLOT_SHORT, MSG_TAKEN,
};
use crate::shared::notification::NotificationType;

use super::rows::{BOOKING_COLUMNS, BookingRow, in_scope};

#[derive(Debug, FromRow)]
pub struct CourtInfo {
    pub id: String,
    #[sqlx(rename = "venueId")]
    pub venue_id: String,
    #[sqlx(rename = "ownerId")]
    pub owner_id: String,
    #[sqlx(rename = "opensAt")]
    pub opens_at: i32,
    #[sqlx(rename = "closesAt")]
    pub closes_at: i32,
    #[sqlx(rename = "priceNormal")]
    pub price_normal: i32,
    #[sqlx(rename = "pricePeak")]
    pub price_peak: i32,
}

#[derive(Debug, Clone, Copy)]
pub enum ExpireBy {
    Booking,
    Court,
    Creator,
    Venue,
    Owner,
}

impl ExpireBy {
    fn filter(self) -> &'static str {
        match self {
            Self::Booking => "id = $1::text::uuid",
            Self::Court => r#""courtId" = $1::text::uuid"#,
            Self::Creator => r#""createdById" = $1::text::uuid"#,
            Self::Venue => {
                r#""courtId" IN (SELECT c.id FROM "Court" c WHERE c."venueId" = $1::text::uuid)"#
            }
            Self::Owner => {
                r#""courtId" IN (SELECT c.id FROM "Court" c JOIN "Venue" v ON v.id = c."venueId" WHERE v."ownerId" = $1::text::uuid)"#
            }
        }
    }
}

pub struct NewBooking<'a> {
    pub court: &'a CourtInfo,
    pub series_id: Option<Uuid>,
    pub start_ms: i64,
    pub end_ms: i64,
    pub status: BookingStatus,
    pub source: BookingSource,
    pub created_by: Uuid,
    pub customer_name: Option<&'a str>,
    pub customer_phone: Option<&'a str>,
    pub price_total: i64,
    pub deadline_ms: Option<i64>,
    pub confirmed_ms: Option<i64>,
    pub created_ms: i64,
}

pub fn assert_slot(start: OffsetDateTime, end: OffsetDateTime) -> Result<(), AppError> {
    if !is_on_grid(start) || !is_on_grid(end) {
        return Err(AppError::bad_request(MSG_SLOT_GRID));
    }
    if !is_long_enough(start, end) {
        return Err(AppError::bad_request(MSG_SLOT_SHORT));
    }
    Ok(())
}

pub fn assert_open(
    court: &CourtInfo,
    start: OffsetDateTime,
    end: OffsetDateTime,
) -> Result<(), AppError> {
    let start_minute = i128::from(minute_of_day_vn(start));
    let end_minute = start_minute + (to_unix_ms(end) - to_unix_ms(start)) / MINUTE_MS;
    if start_minute < i128::from(court.opens_at) || end_minute > i128::from(court.closes_at) {
        return Err(AppError::bad_request(MSG_CLOSED));
    }
    Ok(())
}

pub fn assert_scope(court: &CourtInfo, scope: VenueScope) -> Result<(), AppError> {
    if !in_scope(scope, &court.venue_id, &court.owner_id)? {
        return Err(AppError::not_found(MSG_COURT_NOT_FOUND));
    }
    Ok(())
}

pub async fn find_court(conn: &mut PgConnection, court_id: &str) -> Result<CourtInfo, AppError> {
    sqlx::query_as(
        r#"SELECT c.id::text AS id, v.id::text AS "venueId", v."ownerId"::text AS "ownerId",
               v."opensAt", v."closesAt", c."priceNormal", c."pricePeak"
           FROM "Court" c JOIN "Venue" v ON v.id = c."venueId"
           WHERE c.id = $1::text::uuid"#,
    )
    .bind(court_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| AppError::not_found(MSG_COURT_NOT_FOUND))
}

pub async fn lock_venue_of(
    conn: &mut PgConnection,
    court_id: &str,
    scope: Option<VenueScope>,
) -> Result<(), AppError> {
    let venue_id: String =
        sqlx::query_scalar(r#"SELECT "venueId"::text FROM "Court" WHERE id = $1::text::uuid"#)
            .bind(court_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| AppError::not_found(MSG_COURT_NOT_FOUND))?;
    sqlx::query(r#"SELECT id FROM "Venue" WHERE id = $1::text::uuid FOR SHARE"#)
        .bind(&venue_id)
        .execute(&mut *conn)
        .await?;
    let Some(scope) = scope else {
        return Ok(());
    };
    let owner: Option<String> =
        sqlx::query_scalar(r#"SELECT "ownerId"::text FROM "Venue" WHERE id = $1::text::uuid"#)
            .bind(&venue_id)
            .fetch_optional(&mut *conn)
            .await?;
    match owner {
        Some(owner) if in_scope(scope, &venue_id, &owner)? => Ok(()),
        _ => Err(AppError::not_found(MSG_COURT_NOT_FOUND)),
    }
}

pub async fn lock_court(conn: &mut PgConnection, court_id: &str) -> Result<(), AppError> {
    sqlx::query(r#"SELECT 1 FROM "Court" WHERE "id" = $1::text::uuid FOR UPDATE"#)
        .bind(court_id)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn expire_bookings(
    conn: &mut PgConnection,
    by: ExpireBy,
    id: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    let sql = format!(
        r#"WITH expired AS (
             UPDATE "Booking" SET status = 'EXPIRED'
             WHERE id IN (
               SELECT id FROM "Booking" WHERE {} AND status = 'PENDING'
                 AND "confirmDeadline" < to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               ORDER BY id FOR UPDATE
             )
             RETURNING id
           )
           UPDATE "Match" SET status = 'CANCELLED'
           WHERE id IN (
             SELECT m.id FROM "Match" m
             WHERE m."bookingId" IN (SELECT id FROM expired) AND m.status IN ('OPEN', 'FULL')
             ORDER BY m.id FOR UPDATE
           )"#,
        by.filter()
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(now_ms)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn finish_past_matches(
    conn: &mut PgConnection,
    creator_id: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE "Match" SET status = 'FINISHED'
           WHERE id IN (
             SELECT m.id FROM "Match" m
             JOIN "Booking" b ON b.id = m."bookingId"
             WHERE b."createdById" = $1::text::uuid AND b.status = 'CONFIRMED'
               AND b."endAt" <= to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               AND m.status IN ('OPEN', 'FULL')
             ORDER BY m.id FOR UPDATE
           )"#,
    )
    .bind(creator_id)
    .bind(now_ms)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn insert_booking(
    conn: &mut PgConnection,
    new: &NewBooking<'_>,
) -> Result<BookingRow, AppError> {
    let sql = format!(
        r#"INSERT INTO "Booking" AS b (id, "courtId", "seriesId", "startAt", "endAt", status, source,
               "createdById", "customerName", "customerPhone", "priceTotal", "confirmDeadline", "confirmedAt", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid,
               to_timestamp($4::bigint::double precision / 1000)::timestamptz(3),
               to_timestamp($5::bigint::double precision / 1000)::timestamptz(3),
               $6::text::"BookingStatus", $7::text::"BookingSource", $8::text::uuid, $9, $10, $11::bigint::int,
               to_timestamp($12::bigint::double precision / 1000)::timestamptz(3),
               to_timestamp($13::bigint::double precision / 1000)::timestamptz(3),
               to_timestamp($14::bigint::double precision / 1000)::timestamptz(3))
           RETURNING {BOOKING_COLUMNS}"#
    );
    Ok(sqlx::query_as(&sql)
        .bind(Uuid::now_v7().to_string())
        .bind(&new.court.id)
        .bind(new.series_id.map(|id| id.to_string()))
        .bind(new.start_ms)
        .bind(new.end_ms)
        .bind(new.status.as_str())
        .bind(new.source.as_str())
        .bind(new.created_by.to_string())
        .bind(new.customer_name)
        .bind(new.customer_phone)
        .bind(new.price_total)
        .bind(new.deadline_ms)
        .bind(new.confirmed_ms)
        .bind(new.created_ms)
        .fetch_one(conn)
        .await?)
}

pub fn taken_on_overlap(error: AppError) -> AppError {
    match error {
        AppError::Db(db) if is_exclusion_violation(&db) => AppError::conflict_nestjs(MSG_TAKEN),
        other => other,
    }
}

pub async fn cancel_match_of_booking(
    conn: &mut PgConnection,
    clock: &dyn Clock,
    booking_id: &str,
) -> Result<(), AppError> {
    let found: Option<String> = sqlx::query_scalar(
        r#"SELECT id::text FROM "Match" WHERE "bookingId" = $1::text::uuid AND status IN ('OPEN', 'FULL')"#,
    )
    .bind(booking_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(match_id) = found else {
        return Ok(());
    };
    let players: Vec<String> = sqlx::query_scalar(
        r#"SELECT "userId"::text FROM "MatchPlayer" WHERE "matchId" = $1::text::uuid AND status = 'ACTIVE'"#,
    )
    .bind(&match_id)
    .fetch_all(&mut *conn)
    .await?;
    sqlx::query(r#"UPDATE "Match" SET status = 'CANCELLED' WHERE id = $1::text::uuid"#)
        .bind(&match_id)
        .execute(&mut *conn)
        .await?;
    for player in players {
        create_notification(
            conn,
            clock,
            &player,
            NotificationType::MatchCancelled,
            booking_id,
            Some(&match_id),
        )
        .await?;
    }
    Ok(())
}
