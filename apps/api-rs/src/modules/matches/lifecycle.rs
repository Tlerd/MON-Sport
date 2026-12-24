use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::bookings::store::{
    ExpireBy, FinishBy, expire_bookings, finish_past_matches, lock_court, lock_venue_of,
};
use crate::modules::database::{conflict_on_deadlock, is_app_unique_violation};
use crate::modules::notifications::service::create_notification;
use crate::shared::booking::{BookingSource, BookingStatus, Sport};
use crate::shared::booking_time::{CancelDecision, from_unix_ms, user_cancel_decision};
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::match_input::NewMatch;
use crate::shared::match_views::MatchView;
use crate::shared::messages::{
    MSG_ALREADY_HAS_MATCH, MSG_BOOKING_NOT_FOUND, MSG_BUSY, MSG_CALL_OWNER,
    MSG_MATCH_NOT_CANCELLABLE, MSG_MATCH_NOT_FOUND, MSG_NOT_OPENABLE,
};
use crate::shared::notification::NotificationType;

use super::rows::{MatchRow, fetch_match};

#[derive(sqlx::FromRow)]
struct BookingFacts {
    #[sqlx(rename = "courtId")]
    court_id: String,
    #[sqlx(rename = "createdById")]
    created_by_id: String,
    source: BookingSource,
    status: BookingStatus,
    #[sqlx(rename = "startMs")]
    start_ms: i64,
    sport: Sport,
    #[sqlx(rename = "hasMatch")]
    has_match: bool,
}

const BOOKING_FACTS: &str = r#"SELECT b."courtId"::text AS "courtId", b."createdById"::text AS "createdById",
    b.source, b.status, (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint AS "startMs", c.sport,
    EXISTS (SELECT 1 FROM "Match" m WHERE m."bookingId" = b.id) AS "hasMatch"
    FROM "Booking" b JOIN "Court" c ON c.id = b."courtId" WHERE b.id = $1::text::uuid"#;

impl BookingFacts {
    fn opened_by(self, user_id: Uuid) -> Result<Option<Self>, AppError> {
        let own = self.source == BookingSource::App && db_uuid(&self.created_by_id)? == user_id;
        Ok(own.then_some(self))
    }
}

struct Opening<'a> {
    user_id: Uuid,
    court_id: String,
    input: &'a NewMatch,
    now_ms: i64,
}

async fn open_once(state: &AppState, opening: &Opening<'_>) -> Result<MatchRow, AppError> {
    let not_found = || AppError::not_found(MSG_BOOKING_NOT_FOUND);
    let booking_id = opening.input.booking_id.to_string();
    let mut tx = state.db.begin().await?;
    lock_venue_of(&mut tx, &opening.court_id, None).await?;
    lock_court(&mut tx, &opening.court_id).await?;
    let booking: Option<BookingFacts> = sqlx::query_as(BOOKING_FACTS)
        .bind(&booking_id)
        .fetch_optional(&mut *tx)
        .await?;
    let booking = booking
        .ok_or_else(not_found)?
        .opened_by(opening.user_id)?
        .ok_or_else(not_found)?;
    expire_bookings(&mut tx, ExpireBy::Booking, &booking_id, opening.now_ms).await?;
    if booking.has_match {
        tx.commit().await?;
        return Err(AppError::conflict_nestjs(MSG_ALREADY_HAS_MATCH));
    }
    let current: BookingFacts = sqlx::query_as(BOOKING_FACTS)
        .bind(&booking_id)
        .fetch_one(&mut *tx)
        .await?;
    let open = matches!(
        current.status,
        BookingStatus::Pending | BookingStatus::Confirmed
    );
    if !open || current.start_ms <= opening.now_ms {
        tx.commit().await?;
        return Err(AppError::conflict_nestjs(MSG_NOT_OPENABLE));
    }
    let match_id = Uuid::now_v7().to_string();
    let user = opening.user_id.to_string();
    sqlx::query(
        r#"INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status,
               "joinedCount", "joinMode", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, $4::text::"Sport", $5, $6,
               'OPEN', 1, $7::text::"JoinMode",
               to_timestamp($8::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(&match_id)
    .bind(&booking_id)
    .bind(&user)
    .bind(booking.sport.as_str())
    .bind(opening.input.capacity)
    .bind(opening.input.price_per_slot)
    .bind(opening.input.join_mode.as_str())
    .bind(opening.now_ms)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'ACTIVE',
               to_timestamp($3::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(&match_id)
    .bind(&user)
    .bind(opening.now_ms)
    .execute(&mut *tx)
    .await?;
    let row = fetch_match(&mut tx, &match_id)
        .await?
        .ok_or_else(|| AppError::not_found(MSG_MATCH_NOT_FOUND))?;
    tx.commit().await?;
    Ok(row)
}

pub async fn create(
    state: &AppState,
    user_id: Uuid,
    input: &NewMatch,
) -> Result<MatchView, AppError> {
    let found: Option<BookingFacts> = sqlx::query_as(BOOKING_FACTS)
        .bind(input.booking_id.to_string())
        .fetch_optional(&state.db)
        .await?;
    let found = found
        .map(|booking| booking.opened_by(user_id))
        .transpose()?
        .flatten()
        .ok_or_else(|| AppError::not_found(MSG_BOOKING_NOT_FOUND))?;
    let opening = Opening {
        user_id,
        court_id: found.court_id,
        input,
        now_ms: instant_ms(state.clock.now())?,
    };
    conflict_on_deadlock(
        || async {
            open_once(state, &opening).await.map_err(|error| {
                if is_app_unique_violation(&error) {
                    AppError::conflict_nestjs(MSG_ALREADY_HAS_MATCH)
                } else {
                    error
                }
            })
        },
        MSG_BUSY,
    )
    .await?
    .view()
}

async fn cancel_once(
    state: &AppState,
    court_id: &str,
    match_id: &str,
    user_id: Uuid,
    now_ms: i64,
) -> Result<MatchRow, AppError> {
    let mut tx = state.db.begin().await?;
    lock_venue_of(&mut tx, court_id, None).await?;
    lock_court(&mut tx, court_id).await?;
    let booking_id: String = sqlx::query_scalar(
        r#"SELECT "bookingId"::text FROM "Match" WHERE id = $1::text::uuid AND "hostId" = $2::text::uuid"#,
    )
    .bind(match_id)
    .bind(user_id.to_string())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found(MSG_MATCH_NOT_FOUND))?;
    expire_bookings(&mut tx, ExpireBy::Booking, &booking_id, now_ms).await?;
    finish_past_matches(&mut tx, FinishBy::Booking, &booking_id, now_ms).await?;
    let (status, booking_status, start_ms): (String, BookingStatus, i64) = sqlx::query_as(
        r#"SELECT m.status::text, b.status, (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint
           FROM "Match" m JOIN "Booking" b ON b.id = m."bookingId" WHERE m.id = $1::text::uuid"#,
    )
    .bind(match_id)
    .fetch_one(&mut *tx)
    .await?;
    let decision = from_unix_ms(i128::from(start_ms))
        .zip(from_unix_ms(i128::from(now_ms)))
        .map(|(start, now)| user_cancel_decision(booking_status, start, now));
    let refused = match decision {
        _ if status != "OPEN" && status != "FULL" => Some(MSG_MATCH_NOT_CANCELLABLE),
        Some(CancelDecision::Allow) => None,
        Some(CancelDecision::CallOwner) => Some(MSG_CALL_OWNER),
        _ => Some(MSG_MATCH_NOT_CANCELLABLE),
    };
    if let Some(message) = refused {
        tx.commit().await?;
        return Err(AppError::conflict_nestjs(message));
    }
    sqlx::query(
        r#"UPDATE "Booking" SET status = 'CANCELLED',
               "cancelledAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid"#,
    )
    .bind(&booking_id)
    .bind(now_ms)
    .execute(&mut *tx)
    .await?;
    sqlx::query(r#"UPDATE "Match" SET status = 'CANCELLED' WHERE id = $1::text::uuid"#)
        .bind(match_id)
        .execute(&mut *tx)
        .await?;
    let row = fetch_match(&mut tx, match_id)
        .await?
        .ok_or_else(|| AppError::not_found(MSG_MATCH_NOT_FOUND))?;
    let players: Vec<String> = sqlx::query_scalar(
        r#"SELECT "userId"::text FROM "MatchPlayer" WHERE "matchId" = $1::text::uuid AND status = 'ACTIVE'"#,
    )
    .bind(match_id)
    .fetch_all(&mut *tx)
    .await?;
    for player in players {
        create_notification(
            &mut tx,
            state.clock.as_ref(),
            &player,
            NotificationType::MatchCancelled,
            &booking_id,
            Some(match_id),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(row)
}

pub async fn cancel(
    state: &AppState,
    user_id: Uuid,
    match_id: Uuid,
) -> Result<MatchView, AppError> {
    let id = match_id.to_string();
    let court_id: String = sqlx::query_scalar(
        r#"SELECT b."courtId"::text FROM "Match" m JOIN "Booking" b ON b.id = m."bookingId"
           WHERE m.id = $1::text::uuid AND m."hostId" = $2::text::uuid"#,
    )
    .bind(&id)
    .bind(user_id.to_string())
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found(MSG_MATCH_NOT_FOUND))?;
    let now_ms = instant_ms(state.clock.now())?;
    conflict_on_deadlock(
        || cancel_once(state, &court_id, &id, user_id, now_ms),
        MSG_BUSY,
    )
    .await?
    .view()
}
