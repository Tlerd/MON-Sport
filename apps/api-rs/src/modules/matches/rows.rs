use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::bookings::store::{ExpireBy, FinishBy, expire_bookings, finish_past_matches};
use crate::modules::database::retry_on_deadlock;
use crate::shared::account::SkillLevel;
use crate::shared::booking::{BookingStatus, Sport};
use crate::shared::booking_views::MatchStatus;
use crate::shared::convert::{db_uuid, iso_from_ms};
use crate::shared::match_views::{
    JoinMode, MatchDetailView, MatchPlayerView, MatchView, MatchViewerRole, RequestState,
};
use crate::shared::messages::{MSG_BUSY, MSG_MATCH_NOT_FOUND};

#[derive(Debug, FromRow)]
pub struct MatchRow {
    id: String,
    #[sqlx(rename = "bookingId")]
    booking_id: String,
    #[sqlx(rename = "hostId")]
    host_id: String,
    #[sqlx(rename = "hostName")]
    host_name: String,
    #[sqlx(rename = "hostSkillLevel")]
    host_skill_level: Option<SkillLevel>,
    sport: Sport,
    capacity: i32,
    #[sqlx(rename = "joinedCount")]
    joined_count: i32,
    #[sqlx(rename = "pricePerSlot")]
    price_per_slot: i32,
    status: MatchStatus,
    #[sqlx(rename = "joinMode")]
    join_mode: JoinMode,
    #[sqlx(rename = "bookingStatus")]
    booking_status: BookingStatus,
    #[sqlx(rename = "startMs")]
    start_ms: i64,
    #[sqlx(rename = "endMs")]
    end_ms: i64,
    #[sqlx(rename = "courtName")]
    court_name: String,
    #[sqlx(rename = "venueName")]
    venue_name: String,
    #[sqlx(rename = "venueAddress")]
    venue_address: String,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
}

#[derive(Debug, FromRow)]
struct PlayerRow {
    #[sqlx(rename = "userId")]
    user_id: String,
    name: String,
    phone: String,
    #[sqlx(rename = "joinedMs")]
    joined_ms: i64,
}

pub struct Detail {
    row: MatchRow,
    players: Vec<PlayerRow>,
    requests: Vec<(String, String)>,
}

pub fn match_sql(tail: &str) -> String {
    format!(
        r#"SELECT m.id::text AS id, m."bookingId"::text AS "bookingId", m."hostId"::text AS "hostId",
               u.name AS "hostName", u."skillLevel" AS "hostSkillLevel", m.sport, m.capacity,
               m."joinedCount", m."pricePerSlot", m.status, m."joinMode", b.status AS "bookingStatus",
               (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint AS "startMs",
               (EXTRACT(EPOCH FROM b."endAt") * 1000)::bigint AS "endMs",
               c.name AS "courtName", v.name AS "venueName", v.address AS "venueAddress",
               (EXTRACT(EPOCH FROM m."createdAt") * 1000)::bigint AS "createdMs"
           FROM "Match" m
           JOIN "User" u ON u.id = m."hostId"
           JOIN "Booking" b ON b.id = m."bookingId"
           JOIN "Court" c ON c.id = b."courtId"
           JOIN "Venue" v ON v.id = c."venueId"
           {tail}"#
    )
}

impl MatchRow {
    pub fn view(&self) -> Result<MatchView, AppError> {
        Ok(MatchView {
            id: db_uuid(&self.id)?,
            booking_id: db_uuid(&self.booking_id)?,
            host_id: db_uuid(&self.host_id)?,
            host_name: self.host_name.clone(),
            sport: self.sport,
            capacity: self.capacity,
            joined_count: self.joined_count,
            price_per_slot: self.price_per_slot,
            status: self.status,
            booking_status: self.booking_status,
            start_at: iso_from_ms(self.start_ms)?,
            end_at: iso_from_ms(self.end_ms)?,
            court_name: self.court_name.clone(),
            venue_name: self.venue_name.clone(),
            venue_address: self.venue_address.clone(),
            created_at: iso_from_ms(self.created_ms)?,
            join_mode: self.join_mode,
            host_skill_level: self.host_skill_level,
        })
    }
}

pub async fn fetch_match(
    conn: &mut PgConnection,
    match_id: &str,
) -> Result<Option<MatchRow>, AppError> {
    Ok(sqlx::query_as(&match_sql("WHERE m.id = $1::text::uuid"))
        .bind(match_id)
        .fetch_optional(conn)
        .await?)
}

pub async fn load_detail(
    conn: &mut PgConnection,
    match_id: &str,
    viewer: Uuid,
) -> Result<Detail, AppError> {
    let row = fetch_match(conn, match_id)
        .await?
        .ok_or_else(|| AppError::not_found(MSG_MATCH_NOT_FOUND))?;
    let players = sqlx::query_as(
        r#"SELECT mp."userId"::text AS "userId", u.name, u.phone,
               (EXTRACT(EPOCH FROM mp."joinedAt") * 1000)::bigint AS "joinedMs"
           FROM "MatchPlayer" mp JOIN "User" u ON u.id = mp."userId"
           WHERE mp."matchId" = $1::text::uuid AND mp.status = 'ACTIVE'
           ORDER BY mp."joinedAt" ASC, mp."userId" ASC"#,
    )
    .bind(match_id)
    .fetch_all(&mut *conn)
    .await?;
    let requests = sqlx::query_as(
        r#"SELECT "userId"::text, status::text FROM "MatchPlayer"
           WHERE "matchId" = $1::text::uuid
             AND (status = 'PENDING' OR (status = 'REJECTED' AND "userId" = $2::text::uuid))"#,
    )
    .bind(match_id)
    .bind(viewer.to_string())
    .fetch_all(conn)
    .await?;
    Ok(Detail {
        row,
        players,
        requests,
    })
}

impl Detail {
    pub fn view(&self, viewer: Uuid, now_ms: i64) -> Result<MatchDetailView, AppError> {
        let viewer = viewer.to_string();
        let row = &self.row;
        let viewer_role = if row.host_id == viewer {
            MatchViewerRole::Host
        } else if self.players.iter().any(|p| p.user_id == viewer) {
            MatchViewerRole::Player
        } else {
            MatchViewerRole::None
        };
        let is_host = viewer_role == MatchViewerRole::Host;
        let live =
            matches!(row.status, MatchStatus::Open | MatchStatus::Full) && row.start_ms > now_ms;
        let my_request = self
            .requests
            .iter()
            .find(|(user, _)| *user == viewer)
            .and_then(|(_, status)| match status.as_str() {
                "REJECTED" => Some(RequestState::Rejected),
                "PENDING" if live => Some(RequestState::Pending),
                _ => None,
            });
        let pending = self
            .requests
            .iter()
            .filter(|(_, status)| live && status == "PENDING")
            .count();
        let players = self
            .players
            .iter()
            .map(|p| {
                Ok(MatchPlayerView {
                    user_id: db_uuid(&p.user_id)?,
                    name: p.name.clone(),
                    phone: is_host.then(|| p.phone.clone()),
                    joined_at: iso_from_ms(p.joined_ms)?,
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        Ok(MatchDetailView {
            base: row.view()?,
            players,
            viewer_role,
            my_request,
            pending_count: is_host.then_some(pending as i64),
        })
    }
}

pub async fn booking_of_match(pool: &PgPool, match_id: &str) -> Result<(String, String), AppError> {
    sqlx::query_as(
        r#"SELECT "bookingId"::text, "hostId"::text FROM "Match" WHERE id = $1::text::uuid"#,
    )
    .bind(match_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found(MSG_MATCH_NOT_FOUND))
}

async fn sync_once(pool: &PgPool, booking_id: &str, now_ms: i64) -> Result<(), sqlx::Error> {
    let mut conn = pool.acquire().await?;
    expire_bookings(&mut conn, ExpireBy::Booking, booking_id, now_ms).await?;
    finish_past_matches(&mut conn, FinishBy::Booking, booking_id, now_ms).await
}

pub async fn sync_by_booking(pool: &PgPool, booking_id: &str, now_ms: i64) -> Result<(), AppError> {
    retry_on_deadlock(|| sync_once(pool, booking_id, now_ms), Some(MSG_BUSY)).await
}
