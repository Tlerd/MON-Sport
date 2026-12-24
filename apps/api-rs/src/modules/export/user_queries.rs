use sqlx::{FromRow, PgConnection};

use crate::error::AppError;
use crate::shared::account::SkillLevel;
use crate::shared::booking::{BookingSource, BookingStatus, Role, Sport};
use crate::shared::booking_views::MatchStatus;
use crate::shared::convert::{db_uuid, iso_from_ms, iso_from_ms_opt};
use crate::shared::match_views::JoinMode;

use super::types::{ExportBooking, ExportMatch, ExportProfile};

#[derive(FromRow)]
struct ProfileRow {
    id: String,
    name: String,
    phone: String,
    role: Role,
    #[sqlx(rename = "googleSub")]
    google_sub: Option<String>,
    email: Option<String>,
    #[sqlx(rename = "phoneVerifiedAtMs")]
    phone_verified_at_ms: Option<i64>,
    #[sqlx(rename = "lockedAtMs")]
    locked_at_ms: Option<i64>,
    #[sqlx(rename = "deletedAtMs")]
    deleted_at_ms: Option<i64>,
    #[sqlx(rename = "consentAtMs")]
    consent_at_ms: Option<i64>,
    #[sqlx(rename = "consentVersion")]
    consent_version: Option<String>,
    #[sqlx(rename = "skillLevel")]
    skill_level: Option<SkillLevel>,
    #[sqlx(rename = "sessionsValidFromMs")]
    sessions_valid_from_ms: Option<i64>,
    #[sqlx(rename = "staffVenueId")]
    staff_venue_id: Option<String>,
    #[sqlx(rename = "createdAtMs")]
    created_at_ms: i64,
}

#[derive(FromRow)]
struct BookingRow {
    id: String,
    #[sqlx(rename = "courtId")]
    court_id: String,
    #[sqlx(rename = "seriesId")]
    series_id: Option<String>,
    #[sqlx(rename = "startMs")]
    start_ms: i64,
    #[sqlx(rename = "endMs")]
    end_ms: i64,
    status: BookingStatus,
    source: BookingSource,
    #[sqlx(rename = "createdById")]
    created_by_id: String,
    #[sqlx(rename = "customerName")]
    customer_name: Option<String>,
    #[sqlx(rename = "customerPhone")]
    customer_phone: Option<String>,
    #[sqlx(rename = "priceTotal")]
    price_total: i32,
    #[sqlx(rename = "paidAtVenue")]
    paid_at_venue: bool,
    #[sqlx(rename = "deadlineMs")]
    deadline_ms: Option<i64>,
    #[sqlx(rename = "confirmedMs")]
    confirmed_ms: Option<i64>,
    #[sqlx(rename = "cancelledMs")]
    cancelled_ms: Option<i64>,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
}

#[derive(FromRow)]
struct MatchRow {
    id: String,
    #[sqlx(rename = "bookingId")]
    booking_id: String,
    #[sqlx(rename = "hostId")]
    host_id: String,
    sport: Sport,
    capacity: i32,
    #[sqlx(rename = "pricePerSlot")]
    price_per_slot: i32,
    status: MatchStatus,
    #[sqlx(rename = "joinedCount")]
    joined_count: i32,
    #[sqlx(rename = "joinMode")]
    join_mode: JoinMode,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
    #[sqlx(rename = "playerStatus")]
    player_status: Option<String>,
    #[sqlx(rename = "joinedMs")]
    joined_ms: Option<i64>,
    #[sqlx(rename = "leftMs")]
    left_ms: Option<i64>,
}

pub(super) async fn fetch_profile(
    conn: &mut PgConnection,
    user_id: &str,
) -> Result<Option<ExportProfile>, AppError> {
    let row: Option<ProfileRow> = sqlx::query_as(
        r#"SELECT id::text AS id, name, phone, role, "googleSub", email,
                  (EXTRACT(EPOCH FROM "phoneVerifiedAt") * 1000)::bigint AS "phoneVerifiedAtMs",
                  (EXTRACT(EPOCH FROM "lockedAt") * 1000)::bigint AS "lockedAtMs",
                  (EXTRACT(EPOCH FROM "deletedAt") * 1000)::bigint AS "deletedAtMs",
                  (EXTRACT(EPOCH FROM "consentAt") * 1000)::bigint AS "consentAtMs",
                  "consentVersion", "skillLevel",
                  (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint AS "sessionsValidFromMs",
                  "staffVenueId"::text AS "staffVenueId",
                  (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint AS "createdAtMs"
           FROM "User"
           WHERE id = $1::text::uuid"#,
    )
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    row.map(|r| {
        Ok(ExportProfile {
            id: db_uuid(&r.id)?,
            name: r.name,
            phone: r.phone,
            role: r.role,
            google_sub: r.google_sub,
            email: r.email,
            phone_verified_at: iso_from_ms_opt(r.phone_verified_at_ms)?,
            locked_at: iso_from_ms_opt(r.locked_at_ms)?,
            deleted_at: iso_from_ms_opt(r.deleted_at_ms)?,
            consent_at: iso_from_ms_opt(r.consent_at_ms)?,
            consent_version: r.consent_version,
            skill_level: r.skill_level,
            sessions_valid_from: iso_from_ms_opt(r.sessions_valid_from_ms)?,
            staff_venue_id: r.staff_venue_id.as_deref().map(db_uuid).transpose()?,
            created_at: iso_from_ms(r.created_at_ms)?,
        })
    })
    .transpose()
}

pub(super) async fn fetch_bookings(
    conn: &mut PgConnection,
    user_id: &str,
) -> Result<Vec<ExportBooking>, AppError> {
    let rows: Vec<BookingRow> = sqlx::query_as(
        r#"SELECT id::text AS id, "courtId"::text AS "courtId", "seriesId"::text AS "seriesId",
                  (EXTRACT(EPOCH FROM "startAt") * 1000)::bigint AS "startMs",
                  (EXTRACT(EPOCH FROM "endAt") * 1000)::bigint AS "endMs",
                  status, source, "createdById"::text AS "createdById",
                  CASE WHEN source = 'APP' THEN "customerName" END AS "customerName",
                  CASE WHEN source = 'APP' THEN "customerPhone" END AS "customerPhone",
                  "priceTotal", "paidAtVenue",
                  (EXTRACT(EPOCH FROM "confirmDeadline") * 1000)::bigint AS "deadlineMs",
                  (EXTRACT(EPOCH FROM "confirmedAt") * 1000)::bigint AS "confirmedMs",
                  (EXTRACT(EPOCH FROM "cancelledAt") * 1000)::bigint AS "cancelledMs",
                  (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint AS "createdMs"
           FROM "Booking"
           WHERE "createdById" = $1::text::uuid
           ORDER BY "createdAt" ASC, id ASC"#,
    )
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|r| {
            let is_app = r.source == BookingSource::App;
            Ok(ExportBooking {
                id: db_uuid(&r.id)?,
                court_id: db_uuid(&r.court_id)?,
                series_id: r.series_id.as_deref().map(db_uuid).transpose()?,
                start_at: iso_from_ms(r.start_ms)?,
                end_at: iso_from_ms(r.end_ms)?,
                status: r.status,
                source: r.source,
                created_by_id: db_uuid(&r.created_by_id)?,
                customer_name: is_app.then_some(r.customer_name).flatten(),
                customer_phone: is_app.then_some(r.customer_phone).flatten(),
                price_total: r.price_total,
                paid_at_venue: r.paid_at_venue,
                confirm_deadline: iso_from_ms_opt(r.deadline_ms)?,
                confirmed_at: iso_from_ms_opt(r.confirmed_ms)?,
                cancelled_at: iso_from_ms_opt(r.cancelled_ms)?,
                created_at: iso_from_ms(r.created_ms)?,
            })
        })
        .collect()
}

pub(super) async fn fetch_matches(
    conn: &mut PgConnection,
    user_id: &str,
) -> Result<Vec<ExportMatch>, AppError> {
    let rows: Vec<MatchRow> = sqlx::query_as(
        r#"SELECT m.id::text AS id, m."bookingId"::text AS "bookingId", m."hostId"::text AS "hostId",
                  m.sport, m.capacity, m."pricePerSlot", m.status, m."joinedCount", m."joinMode",
                  (EXTRACT(EPOCH FROM m."createdAt") * 1000)::bigint AS "createdMs",
                  mp.status::text AS "playerStatus",
                  (EXTRACT(EPOCH FROM mp."joinedAt") * 1000)::bigint AS "joinedMs",
                  (EXTRACT(EPOCH FROM mp."leftAt") * 1000)::bigint AS "leftMs"
           FROM "Match" m
           LEFT JOIN "MatchPlayer" mp ON mp."matchId" = m.id AND mp."userId" = $1::text::uuid
           WHERE m."hostId" = $1::text::uuid OR mp."userId" IS NOT NULL
           ORDER BY m."createdAt" ASC, m.id ASC"#,
    )
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(ExportMatch {
                id: db_uuid(&r.id)?,
                booking_id: db_uuid(&r.booking_id)?,
                host_id: db_uuid(&r.host_id)?,
                sport: r.sport,
                capacity: r.capacity,
                price_per_slot: r.price_per_slot,
                status: r.status,
                joined_count: r.joined_count,
                join_mode: r.join_mode,
                created_at: iso_from_ms(r.created_ms)?,
                player_status: r.player_status,
                joined_at: iso_from_ms_opt(r.joined_ms)?,
                left_at: iso_from_ms_opt(r.left_ms)?,
            })
        })
        .collect()
}
