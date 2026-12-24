use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::bookings::store::{
    ExpireBy, FinishBy, expire_bookings, finish_past_matches, lock_court, lock_venue_of,
};
use crate::shared::booking::BookingStatus;
use crate::shared::match_views::JoinMode;
use crate::shared::messages::MSG_MATCH_NOT_FOUND;

#[derive(Debug, Clone)]
pub struct Target {
    pub court_id: String,
    pub booking_id: String,
    pub match_id: String,
    pub host_id: String,
}

#[derive(FromRow)]
pub struct Locked {
    pub status: String,
    #[sqlx(rename = "joinMode")]
    pub join_mode: JoinMode,
    #[sqlx(rename = "joinedCount")]
    pub joined_count: i32,
    pub capacity: i32,
    #[sqlx(rename = "bookingStatus")]
    pub booking_status: BookingStatus,
    #[sqlx(rename = "startMs")]
    pub start_ms: i64,
    #[sqlx(rename = "playerStatus")]
    pub player_status: Option<String>,
    #[sqlx(rename = "leftMs")]
    pub left_ms: Option<i64>,
}

impl Locked {
    pub fn is_open(&self) -> bool {
        self.status == "OPEN" || self.status == "FULL"
    }

    pub fn is_live(&self, now_ms: i64) -> bool {
        self.is_open()
            && matches!(
                self.booking_status,
                BookingStatus::Pending | BookingStatus::Confirmed
            )
            && self.start_ms > now_ms
    }

    pub fn is_full(&self) -> bool {
        self.joined_count >= self.capacity || self.status == "FULL"
    }
}

pub async fn find_target(state: &AppState, match_id: Uuid) -> Result<Target, AppError> {
    let id = match_id.to_string();
    let (court_id, booking_id, host_id): (String, String, String) = sqlx::query_as(
        r#"SELECT b."courtId"::text, m."bookingId"::text, m."hostId"::text
           FROM "Match" m JOIN "Booking" b ON b.id = m."bookingId" WHERE m.id = $1::text::uuid"#,
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found(MSG_MATCH_NOT_FOUND))?;
    Ok(Target {
        court_id,
        booking_id,
        match_id: id,
        host_id,
    })
}

pub async fn lock_match_for_player(
    conn: &mut PgConnection,
    target: &Target,
    user_id: Uuid,
    now_ms: i64,
) -> Result<Locked, AppError> {
    lock_venue_of(conn, &target.court_id, None).await?;
    lock_court(conn, &target.court_id).await?;
    expire_bookings(conn, ExpireBy::Booking, &target.booking_id, now_ms).await?;
    finish_past_matches(conn, FinishBy::Booking, &target.booking_id, now_ms).await?;
    let locked = sqlx::query(r#"SELECT 1 FROM "Match" WHERE "id" = $1::text::uuid FOR UPDATE"#)
        .bind(&target.match_id)
        .execute(&mut *conn)
        .await?;
    if locked.rows_affected() == 0 {
        return Err(AppError::not_found(MSG_MATCH_NOT_FOUND));
    }
    Ok(sqlx::query_as(
        r#"SELECT m.status::text AS status, m."joinMode", m."joinedCount", m.capacity,
               b.status AS "bookingStatus",
               (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint AS "startMs",
               mp.status::text AS "playerStatus",
               (EXTRACT(EPOCH FROM mp."leftAt") * 1000)::bigint AS "leftMs"
           FROM "Match" m
           JOIN "Booking" b ON b.id = m."bookingId"
           LEFT JOIN "MatchPlayer" mp ON mp."matchId" = m.id AND mp."userId" = $2::text::uuid
           WHERE m.id = $1::text::uuid"#,
    )
    .bind(&target.match_id)
    .bind(user_id.to_string())
    .fetch_one(conn)
    .await?)
}

pub async fn notify_lobby(conn: &mut PgConnection, match_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_notify('lobby', $1)")
        .bind(match_id)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn set_joined_count(
    conn: &mut PgConnection,
    match_id: &str,
    joined: i32,
    capacity: i32,
) -> Result<(), sqlx::Error> {
    let status = if joined >= capacity { "FULL" } else { "OPEN" };
    sqlx::query(
        r#"UPDATE "Match" SET "joinedCount" = $2, status = $3::text::"MatchStatus" WHERE id = $1::text::uuid"#,
    )
    .bind(match_id)
    .bind(joined)
    .bind(status)
    .execute(conn)
    .await?;
    Ok(())
}
